                let mut names = String::new();
                let mut args = vec![8, u32::from(served), c.resources.len().try_into().unwrap()];
                for r in &c.resources {
                    args.push(names.len().try_into().unwrap());
                    args.push(r.name.len().try_into().unwrap());
                    names.push_str(&r.name);
                }
                let mut dst = vec![0; 128 + target.len()];
                let answer = format_ffi::ct_calls_statement(
                    &args, target.as_bytes(), names.as_bytes(), &[], &[], &mut [], &mut dst
                ).unwrap();
                let code = (answer >> 32) as u32;
                if code != 0 {
                    let id = match code {
                        16 => "lower-collection-refresh",
                        17 => "type-refresh-not-resource",
                        _ => unreachable!(),
                    };
                    dst.truncate(answer as u32 as usize);
                    return err(id, String::from_utf8(dst).unwrap(), *span);
                }
