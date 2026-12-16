                let mut d = k::gc_frames_delta(0, 0, before.len().try_into().expect("prior dependency count exceeds u32"),
                    after.len().try_into().expect("next dependency count exceeds u32"), 0, 0, false, delta).unwrap();
                loop {
                    let same = match d.action {
                        1..=4 => before[d.i as usize] == after[d.j as usize],
                        5 => {
                            g.invalidate_users();
                            g.users.remove(self.scopes.epoch, &(before[d.i as usize], run.scope.1));
                            false
                        }
                        6 => {
                            g.invalidate_users();
                            g.users.stage_insert(self.scopes.epoch, (after[d.j as usize], run.scope.1), ());
                            false
                        }
                        7 => break,
                        _ => panic!("invalid dependency edit"),
                    };
                    d = k::gc_frames_delta(d.action, d.first, d.left, d.right, d.i, d.j, same, delta).unwrap();
                }
