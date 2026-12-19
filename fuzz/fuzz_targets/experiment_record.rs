#![no_main]

use libfuzzer_sys::fuzz_target;
use vector27_lab::ExperimentRecord;

fuzz_target!(|data: &[u8]| {
    if let Ok(record) = serde_json::from_slice::<ExperimentRecord>(data) {
        let _ = record.observations.len();
    }
});
