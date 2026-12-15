            let (ordinal, code) = codes.next().unwrap();
            let refused = match code >> 32 {
                1 => Some(Fault::new(
                    "K-use",
                    format!("`{name}` names two scenes or prefabs"),
                    "give each scene and prefab a name of its own".into(),
                )),
                3 => {
                    let other = accepted[code as u32 as usize];
                    Some(one_id(&self.infos[other].name, name, format!("scene or prefab {name}")))
                }
                0 => None,
                _ => unreachable!("invalid declaration decision"),
            };
