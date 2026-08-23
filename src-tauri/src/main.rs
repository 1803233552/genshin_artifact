#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Manager, Window, WindowEvent};
use tauri_plugin_window_state::{AppHandleExt, Builder as WindowStateBuilder, StateFlags};
use tokio::fs::{self, OpenOptions};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::time::{sleep, Duration};
use tokio::task::spawn_blocking;

/// 清理 Windows 路径中的 UNC 前缀 (\\?\)
/// 解决中文路径兼容性以及 command.current_dir 不支持 UNC 路径的问题
fn clean_path(path: PathBuf) -> PathBuf {
    let s = path.to_string_lossy();
    if s.starts_with(r"\\?\") {
        PathBuf::from(&s[4..])
    } else {
        path
    }
}

#[tauri::command]
async fn run_yas_artifact(app: AppHandle, argv: String) -> Result<Value, String> {
    let mut possible_paths = Vec::new();

    // 1. 优先尝试主程序同目录及 binaries 子目录
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            possible_paths.push(parent.join("yas_artifact.exe"));
            possible_paths.push(parent.join("binaries").join("yas_artifact.exe"));
        }
    }

    // 2. 尝试资源目录 (Tauri 默认存放位置)
    if let Some(res_dir) = app.path_resolver().resource_dir() {
        possible_paths.push(res_dir.join("yas_artifact.exe"));
        possible_paths.push(res_dir.join("binaries").join("yas_artifact.exe"));
        // 处理可能存在的 _up_ 包装层
        possible_paths.push(res_dir.join("_up_").join("binaries").join("yas_artifact.exe"));
    }

    // 搜索并清理路径
    let binary_path = possible_paths
        .into_iter()
        .map(clean_path)
        .find(|p| p.exists())
        .ok_or_else(|| {
            let res_dir = app.path_resolver().resource_dir().unwrap_or_else(|| PathBuf::from("."));
            format!(
                "无法定位 yas_artifact 可执行文件。请检查是否存在: {}",
                clean_path(res_dir.join("binaries").join("yas_artifact.exe")).display()
            )
        })?;

    let binary_dir = binary_path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    let temp_dir = tempfile::tempdir().map_err(|err| err.to_string())?;
    let output_dir: PathBuf = temp_dir.path().to_path_buf();
    let mut temp_dir_guard = Some(temp_dir);
    let mut log_path: Option<PathBuf> = None;

    let mut args: Vec<String> = if argv.trim().is_empty() {
        Vec::new()
    } else {
        argv
            .split_whitespace()
            .map(|segment| segment.to_string())
            .collect()
    };

    args.push("--format".into());
    args.push("mona".into());
    args.push("--output-dir".into());
    args.push(output_dir.to_string_lossy().to_string());

    let _ = app.emit_all("yas", "started");

    if is_process_elevated() {
        let mut command = Command::new(&binary_path);
        command.current_dir(&binary_dir);
        command.args(&args);
        command.stdin(Stdio::piped());
        command.stdout(Stdio::piped());
        command.stderr(Stdio::piped());

        let mut child = command.spawn().map_err(|err| err.to_string())?;

        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(b"0\n").await;
        }

        if let Some(stdout) = child.stdout.take() {
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                let mut reader = BufReader::new(stdout).lines();
                while let Ok(Some(line)) = reader.next_line().await {
                    let _ = app_clone.emit_all("yas-output", line);
                }
            });
        }

        if let Some(stderr) = child.stderr.take() {
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                let mut reader = BufReader::new(stderr).lines();
                while let Ok(Some(line)) = reader.next_line().await {
                    let _ = app_clone.emit_all("yas-output", format!("[stderr] {}", line));
                }
            });
        }

        let status = child.wait().await.map_err(|err| err.to_string())?;

        if !status.success() {
            let _ = app.emit_all("yas", "exit");
            return Err(format!(
                "yas_artifact 退出状态异常: {}",
                status
                    .code()
                    .map(|code| code.to_string())
                    .unwrap_or_else(|| "unknown".into())
            ));
        }
    } else {
        let log_file_path = output_dir.join("yas_stdout.log");
        log_path = Some(log_file_path.clone());
        OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&log_file_path)
            .await
            .map_err(|err| err.to_string())?;

        let tail_running = Arc::new(AtomicBool::new(true));
        let tail_handle = {
            let app_clone = app.clone();
            let log_clone = log_file_path.clone();
            let tail_flag = tail_running.clone();
            tauri::async_runtime::spawn(async move {
                tail_log_file(app_clone, log_clone, tail_flag).await;
            })
        };

        #[cfg(target_os = "windows")]
        let run_result = run_with_elevation(
            binary_path.as_path(),
            binary_dir.as_path(),
            &args,
            log_file_path.as_path(),
            output_dir.as_path(),
        )
        .await;

        #[cfg(not(target_os = "windows"))]
        let run_result: Result<(), String> = Err("当前平台不支持管理员提权".into());

        tail_running.store(false, Ordering::Relaxed);
        let _ = tail_handle.await;

        sleep(Duration::from_millis(500)).await;
        emit_final_log(&app, &log_file_path).await;

        run_result?;
    }

    let _ = app.emit_all("yas", "exit");

    let mona_path = output_dir.join("mona.json");
    if fs::metadata(&mona_path).await.is_err() {
        let mut err_msg = format!(
            "未生成导出文件：{}",
            mona_path.display()
        );

        if let Some(path) = &log_path {
            if let Ok(log_contents) = fs::read_to_string(path).await {
                let mut lines = log_contents
                    .lines()
                    .rev()
                    .take(20)
                    .collect::<Vec<_>>();
                lines.reverse();
                let snippet = lines.join("\n");
                if !snippet.is_empty() {
                    err_msg.push_str("\n最近日志:\n");
                    err_msg.push_str(&snippet);
                }
            }
        }

        return Err(err_msg);
    }

    let contents = fs::read_to_string(&mona_path)
        .await
        .map_err(|err| err.to_string())?;
    let json: Value = serde_json::from_str(&contents).map_err(|err| err.to_string())?;

    if let Some(dir) = temp_dir_guard.take() {
        let _ = dir.close();
    }

    Ok(json)
}

#[cfg(target_os = "windows")]
fn is_process_elevated() -> bool {
    unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0 }
}

#[cfg(not(target_os = "windows"))]
fn is_process_elevated() -> bool {
    true
}

fn powershell_escape(input: &str) -> String {
    input.replace('\'', "''")
}

#[cfg(target_os = "windows")]
async fn run_with_elevation(
    binary_path: &Path,
    binary_dir: &Path,
    args: &[String],
    log_path: &Path,
    temp_root: &Path,
) -> Result<(), String> {
    let script_path = temp_root.join("run_yas.ps1");
    let ps_args_array = format_powershell_arg_array(args);
    let script_contents = format!(
        "$ErrorActionPreference = 'Stop'\n$utf8NoBom = New-Object System.Text.UTF8Encoding($false)\n$fs = [System.IO.File]::Open({log_path}, [System.IO.FileMode]::Create, [System.IO.FileAccess]::Write, [System.IO.FileShare]::ReadWrite)\n$logWriter = New-Object System.IO.StreamWriter($fs, $utf8NoBom, 4096)\n$logWriter.AutoFlush = $true\ntry {{\n    Set-Location -Path {workdir}\n    $psi = New-Object System.Diagnostics.ProcessStartInfo\n    $psi.FileName = {binary}\n    $psi.WorkingDirectory = {workdir}\n    $psi.UseShellExecute = $false\n    $psi.RedirectStandardInput = $true\n    $psi.RedirectStandardOutput = $true\n    $psi.RedirectStandardError = $true\n    $psi.StandardOutputEncoding = $utf8NoBom\n    $psi.StandardErrorEncoding = $utf8NoBom\n    $psi.CreateNoWindow = $true\n    $psi.Arguments = @({args_array}) -join ' '\n    $process = New-Object System.Diagnostics.Process\n    $process.StartInfo = $psi\n    \n    $outJob = {{\n        param($stream, $writer)\n        while ($line = $stream.ReadLine()) {{\n            $writer.WriteLine($line)\n        }}\n    }}\n    \n    $errJob = {{\n        param($stream, $writer)\n        while ($line = $stream.ReadLine()) {{\n            $writer.WriteLine(\"[stderr] $line\")\n        }}\n    }}\n    \n    $process.Start() | Out-Null\n    $process.StandardInput.WriteLine('0')\n    $process.StandardInput.Flush()\n    $process.StandardInput.Close()\n    \n    $outTask = [PowerShell]::Create().AddScript($outJob).AddArgument($process.StandardOutput).AddArgument($logWriter)\n    $errTask = [PowerShell]::Create().AddScript($errJob).AddArgument($process.StandardError).AddArgument($logWriter)\n    \n    $outHandle = $outTask.BeginInvoke()\n    $errHandle = $errTask.BeginInvoke()\n    \n    $process.WaitForExit()\n    \n    $outTask.EndInvoke($outHandle)\n    $errTask.EndInvoke($errHandle)\n    \n    $outTask.Dispose()\n    $errTask.Dispose()\n    \n    $exitCode = $process.ExitCode\n}} finally {{\n    $logWriter.Dispose()\n    $fs.Dispose()\n}}\nexit $exitCode\n",
        workdir = ps_quote_path(binary_dir),
        binary = ps_quote_path(binary_path),
        args_array = ps_args_array,
        log_path = ps_quote_path(log_path)
    );

    fs::write(&script_path, script_contents)
        .await
        .map_err(|err| err.to_string())?;

    run_powershell_script_elevated(script_path).await
}

#[cfg(target_os = "windows")]
fn ps_quote_path(path: &Path) -> String {
    ps_quote(&path.to_string_lossy())
}

#[cfg(target_os = "windows")]
fn ps_quote(input: &str) -> String {
    format!("'{}'", powershell_escape(input))
}

#[cfg(target_os = "windows")]
fn format_powershell_arg_array(args: &[String]) -> String {
    if args.is_empty() {
        "''".into()
    } else {
        args.iter()
            .map(|arg| ps_quote(arg))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[cfg(target_os = "windows")]
async fn run_powershell_script_elevated(script_path: PathBuf) -> Result<(), String> {
    spawn_blocking(move || execute_runas_powershell(&script_path))
        .await
        .map_err(|err| err.to_string())??;
    Ok(())
}

#[cfg(target_os = "windows")]
fn execute_runas_powershell(script_path: &Path) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::mem::size_of;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
    use windows_sys::Win32::UI::Shell::{ShellExecuteExW, SHELLEXECUTEINFOW, SEE_MASK_NOCLOSEPROCESS};
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

    fn to_wide(input: &str) -> Vec<u16> {
        OsStr::new(input)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    let verb = to_wide("runas");
    let file = to_wide("powershell.exe");
    let params = to_wide(&format!(
        "-NoProfile -NoLogo -ExecutionPolicy Bypass -File \"{}\"",
        script_path.display()
    ));

    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
    info.fMask = SEE_MASK_NOCLOSEPROCESS;
    info.lpVerb = verb.as_ptr();
    info.lpFile = file.as_ptr();
    info.lpParameters = params.as_ptr();
    info.lpDirectory = null();
    info.nShow = SW_HIDE;

    let success = unsafe { ShellExecuteExW(&mut info) };
    if success == 0 {
        return Err("无法启动提权 PowerShell".into());
    }

    if info.hProcess == 0 {
        return Err("未能获取提权进程句柄".into());
    }

    unsafe {
        WaitForSingleObject(info.hProcess, INFINITE);
        let mut exit_code: u32 = 0;
        if GetExitCodeProcess(info.hProcess, &mut exit_code) == 0 {
            CloseHandle(info.hProcess);
            return Err("无法获取提权进程退出码".into());
        }
        CloseHandle(info.hProcess);
        if exit_code != 0 {
            return Err(format!("提权脚本退出码 {}", exit_code));
        }
    }

    Ok(())
}

async fn tail_log_file(app: AppHandle, log_path: PathBuf, running: Arc<AtomicBool>) {
    let mut offset: u64 = 0;
    let mut pending = String::new();

    while running.load(Ordering::Relaxed) {
        if let Ok(contents) = fs::read_to_string(&log_path).await {
            if contents.len() as u64 > offset {
                let new_data = &contents[(offset as usize)..];
                offset = contents.len() as u64;
                pending.push_str(new_data);
                
                while let Some(idx) = pending.find('\n') {
                    let line = pending[..idx].trim_end_matches('\r').to_string();
                    pending.drain(..=idx);
                    if !line.is_empty() {
                        let _ = app.emit_all("yas-output", line);
                    }
                }
            }
        }
        sleep(Duration::from_millis(200)).await;
    }
}

async fn emit_final_log(app: &AppHandle, log_path: &Path) {
    for _ in 0..10 {
        if let Ok(contents) = fs::read_to_string(log_path).await {
            for line in contents.lines() {
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    let _ = app.emit_all("yas-output", trimmed.to_string());
                }
            }
            return;
        }
        sleep(Duration::from_millis(100)).await;
    }
}

#[tauri::command]
fn save_window_state(window: Window) -> Result<(), String> {
    // 如果当前窗口处于最小化，Windows 报告的 outer_size 是仅标题栏的很小尺寸（~160x28）。
    // 跳过 SIZE 标志，仅保存 POSITION 与 MAXIMIZED，让磁盘保留上次正常态尺寸。
    let mut flags = StateFlags::POSITION | StateFlags::MAXIMIZED;
    if !window.is_minimized().unwrap_or(false) {
        flags |= StateFlags::SIZE;
    }
    window.app_handle()
        .save_window_state(flags)
        .map_err(|e| e.to_string())
}

fn main() {
    #[cfg(target_os = "windows")]
    {
        // 1. 自动清理旧的 WebAssembly 缓存文件夹
        // 这样即使用户之前已经堆积了大量缓存，下次启动也会自动清除
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            let cache_path = std::path::PathBuf::from(local_app_data)
                .join("com.dw.genshin-artifact")
                .join("EBWebView")
                .join("Default")
                .join("Code Cache");
            if cache_path.exists() {
                // 尝试删除整个代码缓存目录，如果失败（例如文件被占用）则忽略
                let _ = std::fs::remove_dir_all(cache_path);
            }
        }

        // 2. 禁用未来的 WASM 缓存生成
        std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", "--disable-features=WebAssemblyCodeCache");
    }

    tauri::Builder::default()
        .plugin(WindowStateBuilder::default()
            .with_state_flags(StateFlags::POSITION | StateFlags::SIZE | StateFlags::MAXIMIZED)
            .build())
        .setup(|app| {
            // window-state 插件可能会在恢复状态时将 decorations 改为 true
            // 此处强制确保无边框，防止出现双标题栏
            if let Some(window) = app.get_window("main") {
                let _ = window.set_decorations(false);

                // 保证恢复后的窗口不小于 minWidth/minHeight
                if let Ok(size) = window.inner_size() {
                    let min_w: u32 = 800;
                    let min_h: u32 = 600;
                    let w = size.width.max(min_w);
                    let h = size.height.max(min_h);
                    if w != size.width || h != size.height {
                        let _ = window.set_size(tauri::Size::Physical(tauri::PhysicalSize { width: w, height: h }));
                    }
                }
                // 检查窗口是否最小化，如果是则恢复
                if window.is_minimized().unwrap_or(false) {
                    let _ = window.unminimize();
                }
            }

            // 重命名桌面和开始菜单快捷方式为中文名
            #[cfg(target_os = "windows")]
            {
                let shortcut_name_old = "genshin_artifact";
                let shortcut_name_new = "莫娜占卜铺";
                // 桌面快捷方式
                if let Some(desktop) = tauri::api::path::desktop_dir() {
                    let old_lnk = desktop.join(format!("{}.lnk", shortcut_name_old));
                    let new_lnk = desktop.join(format!("{}.lnk", shortcut_name_new));
                    if old_lnk.exists() {
                        if new_lnk.exists() {
                            let _ = std::fs::remove_file(&old_lnk);
                        } else {
                            let _ = std::fs::rename(&old_lnk, &new_lnk);
                        }
                    }
                }
                // 开始菜单快捷方式
                if let Ok(appdata) = std::env::var("APPDATA") {
                    let start_menu = std::path::PathBuf::from(&appdata)
                        .join("Microsoft")
                        .join("Windows")
                        .join("Start Menu")
                        .join("Programs")
                        .join(shortcut_name_old);
                    if start_menu.exists() {
                        let old_lnk = start_menu.join(format!("{}.lnk", shortcut_name_old));
                        let new_lnk = start_menu.join(format!("{}.lnk", shortcut_name_new));
                        if old_lnk.exists() {
                            if new_lnk.exists() {
                                let _ = std::fs::remove_file(&old_lnk);
                            } else {
                                let _ = std::fs::rename(&old_lnk, &new_lnk);
                            }
                        }
                    }
                }
            }

            Ok(())
        })
        .on_window_event(|event| {
            // 关闭前主动保存窗口状态，防止最小化/异常状态被持久化
            if let WindowEvent::CloseRequested { .. } = event.event() {
                let window = event.window();
                let was_minimized = window.is_minimized().unwrap_or(false);
                if was_minimized {
                    // unminimize 是异步消息，同步保存会读到过渡期的小尺寸 ——
                    // 这里跳过 SIZE 标志，只保存 POSITION 与 MAXIMIZED，避免污染磁盘上的尺寸。
                    let _ = window.app_handle()
                        .save_window_state(StateFlags::POSITION | StateFlags::MAXIMIZED);
                } else {
                    let _ = window.app_handle()
                        .save_window_state(StateFlags::POSITION | StateFlags::SIZE | StateFlags::MAXIMIZED);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            run_yas_artifact,
            run_irminsul,
            save_window_state
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
async fn run_irminsul(app: AppHandle) -> Result<(), String> {
    let mut possible_paths = Vec::new();

    // 1. 尝试主程序同目录及 binaries 子目录
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            possible_paths.push(parent.join("irminsul.exe"));
            possible_paths.push(parent.join("binaries").join("irminsul.exe"));
        }
    }

    // 2. 尝试资源目录 (Tauri 默认存放位置)
    if let Some(res_dir) = app.path_resolver().resource_dir() {
        possible_paths.push(res_dir.join("irminsul.exe"));
        possible_paths.push(res_dir.join("binaries").join("irminsul.exe"));
        possible_paths.push(res_dir.join("_up_").join("binaries").join("irminsul.exe"));
    }

    let binary_path = possible_paths
        .into_iter()
        .map(clean_path)
        .find(|p| p.exists())
        .ok_or_else(|| {
            let res_dir = app.path_resolver().resource_dir().unwrap_or_else(|| PathBuf::from("."));
            format!(
                "无法定位内置的 Irminsul 插件。请检查是否存在: {}",
                clean_path(res_dir.join("binaries").join("irminsul.exe")).display()
            )
        })?;

    // 启动 irminsul，带上 headless 参数
    Command::new(binary_path)
        .arg("--headless")
        .spawn()
        .map_err(|e| format!("启动失败: {}", e))?;

    Ok(())
}

