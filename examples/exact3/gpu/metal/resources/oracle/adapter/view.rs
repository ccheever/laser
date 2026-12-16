                Command::CreateTextureView(_, texture) | Command::CreateTextureViewMip { texture, .. } => {
                    let tex = r.texture(texture.index);
                    let range = match cmd {
                        Command::CreateTextureViewMip {base_mip, mip_count, ..} => Some((*base_mip, *mip_count)),
                        _ => None,
                    };
                    let (base, count) = range.unwrap_or_default();
                    let mut metadata = gm_resources::GmView::default();
                    let create = gm_resources::gm_resources_view(
                        &mut metadata, id as u64 + 1, texture.index, tex.metadata.levels,
                        tex.desc.usage.0, base, count, range.is_some(),
                    ).unwrap();
                    let raw = if create {
                        ffi::mip_view(&tex.raw, metadata.base_mip, metadata.mip_count)
                            .ok_or_else(|| fail("Metal mip texture view allocation failed; fix: check mip range".into()))?
                    } else {
                        tex.raw.clone()
                    };
                    Object::View(ViewData { raw, metadata })
                }
