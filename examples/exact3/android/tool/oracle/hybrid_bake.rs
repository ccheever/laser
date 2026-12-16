// LiveTools' bake_shaders package choice. The overlay's LiveTools asks K
// (at_hybrid_bake); this module, appended to the overlay's hybrid_verify.rs
// only, compares K with the expression unmodified Rust evaluates there, over
// the unmodified BUILT_IN_WORLDS table, on generated world names. LiveTools
// itself runs cargo and the SDK, so it is not called here.
#[cfg(test)]
mod generated_bake {
    use super::*;

    fn rust(world: &str) -> Option<&'static str> {
        BUILT_IN_WORLDS
            .iter()
            .find(|spec| spec.stem == world && spec.uses_world_bake_example)
            .map(|spec| spec.crate_package)
    }

    fn k(world: &str) -> std::result::Result<Option<String>, String> {
        let mut package = [0u8; 23];
        let n = crate::ffi::at_hybrid_bake(world.as_bytes(), &mut package).map_err(|e| format!("{e:?}"))?;
        if n < 0 {
            return Err("refused".into());
        }
        Ok((n > 0).then(|| String::from_utf8(package[..n as usize].to_vec()).unwrap()))
    }

    #[test]
    fn generated_bake() {
        let Ok(path) = std::env::var("AT_BAKE_OUT") else { return };
        let count: u64 = std::env::var("AT_BAKE_CASES").unwrap().parse().unwrap();
        let pieces = ["plant", "-", "life", "vector", "swarm", "chrono", "bounce", "drift", "greybox", "exact-game-", " ", "\u{e9}", "\0", "x", ""];
        let stems: Vec<&str> = BUILT_IN_WORLDS.iter().map(|spec| spec.stem).collect();
        let (mut differ, mut baked, mut other) = (0u64, 0u64, 0u64);
        let mut first = Vec::new();
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut next = || { state ^= state << 13; state ^= state >> 7; state ^= state << 17; state };
        for n in 0..count {
            let r = next();
            let mut world = match r % 4 {
                0 | 1 => stems[(r >> 8) as usize % stems.len()].to_string(),
                _ => (0..(r >> 8) % 5).map(|i| pieces[((r >> (16 + 4 * i)) % pieces.len() as u64) as usize]).collect(),
            };
            match (r >> 40) % 8 {
                0 if !world.is_empty() => { world.pop(); }
                1 => world.push(' '),
                2 => world = world.to_uppercase(),
                3 => world.insert(0, 'x'),
                _ => {}
            }
            let want = rust(&world);
            let got = k(&world);
            if want.is_some() { baked += 1 } else { other += 1 }
            if got != Ok(want.map(str::to_owned)) {
                differ += 1;
                if first.len() < 5 { first.push(format!("{n} {world:?} {want:?} {got:?}")); }
            }
        }
        std::fs::write(path, format!("{count} {differ} {baked} {other}\n{}", first.join("\n"))).unwrap();
    }
}
