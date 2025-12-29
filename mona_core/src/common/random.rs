use rand::rngs::StdRng;
use rand::{SeedableRng, Rng};
use std::cell::RefCell;

#[cfg(target_family = "wasm")]
use js_sys::Date;

#[cfg(not(target_family = "wasm"))]
use std::time::SystemTime;

thread_local! {
    static RNG: RefCell<StdRng> = RefCell::new({
        #[cfg(target_family = "wasm")]
        let seed = Date::now() as u64;

        #[cfg(not(target_family = "wasm"))]
        let seed = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;

        StdRng::seed_from_u64(seed)
    });
}

pub fn get_rng() -> StdRng {
    RNG.with(|rng| {
        let mut r = rng.borrow_mut();
        let seed: u64 = r.gen();
        StdRng::seed_from_u64(seed)
    })
}
