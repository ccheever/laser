        let entry = |name: &str, stage| {
            let held = variant.stage(name.as_bytes(), stage);
            let reflected = held.is_none() && variant.reflection.entries.iter()
                .any(|e| e.stage == stage && e.name == name);
            match gm_preflight::gm_stage(held.is_some(), stage == Stages::Vertex, reflected).unwrap() {
                0 => Ok(held.unwrap().entry),
                1 => Err("baked shader vertex entry; fix: choose a reflected vertex entry".to_string()),
                2 => Err(format!("Metal variant holds no vertex entry `{name}`: its vertex layouts do not supply every location it reads; fix: supply each input location")),
                3 => Err("baked shader fragment entry; fix: choose a reflected fragment entry".to_string()),
                _ => unreachable!(),
            }
        };
