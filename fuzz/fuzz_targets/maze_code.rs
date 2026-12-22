#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| amazeing::fuzzing::maze_code(data));
