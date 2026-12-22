#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| amazeing::fuzzing::theme(data));
