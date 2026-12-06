#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    oxblade_basecoat_fuzz::component_render::run(data);
});
