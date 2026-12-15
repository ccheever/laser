                    let stand = match stand {
                        Stand::Free => 0,
                        Stand::Open => 1,
                        Stand::Held => 2,
                    };
                    let mut answer = 0;
                    loop {
                        let action = regions_k::ffi::cr_gate(
                            stand,
                            crate::count32(self.inside)?,
                            slots.call.is_some(),
                            sole.is_some() && self.keep.is_some(),
                            answer,
                        )
                        .unwrap();
                        match action {
                            0 => break,
                            4 | 5 => {
                                answer = 1 + u32::from(self.keep.as_deref().unwrap().keeps(
                                    p,
                                    sole.unwrap(),
                                    action == 5,
                                ));
                            }
                            3 => {
                                let region = sole.unwrap();
                                let site = slots.site(region, path, context);
                                let (children, bytes) = self.keep.as_deref_mut().unwrap().render(
                                    forest,
                                    site,
                                    p,
                                    scope,
                                    self.writes,
                                    live,
                                )?;
                                self.charge(bytes, &[])
                                    .map_err(|e| e.at(ReadSite::Region(region)))?;
                                node.children = children;
                                break;
                            }
                            1 | 2 => {
                                let open = (action - 1) as usize;
                                self.inside += open;
                                let below = self.append(
                                    (Group::Node(*id), path.as_str()),
                                    scope,
                                    context,
                                    live,
                                    &mut node.children,
                                    slots,
                                );
                                self.inside -= open;
                                below?;
                                break;
                            }
                            _ => unreachable!(),
                        }
                    }
