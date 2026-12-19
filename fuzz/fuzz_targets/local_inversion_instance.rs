#![no_main]

use libfuzzer_sys::fuzz_target;
use vector27_problems::LocalInversionInstance;

fuzz_target!(|data: &[u8]| {
    if let Ok(instance) = serde_json::from_slice::<LocalInversionInstance>(data) {
        let _ = instance.map.linear.rank();
    }
});
