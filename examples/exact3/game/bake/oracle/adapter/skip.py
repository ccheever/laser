lib.write_text(lib.read_text().replace('k::gb_lookup(&self.handles,handle).unwrap()','u32::MAX'))
cargo('--lib','compute_only_and_mixed_modules_capture_bake_and_verify',refusal=True)
