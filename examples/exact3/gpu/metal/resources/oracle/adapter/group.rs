                    resource_width(entries.len()).map_err(fail)?;
                    let keys = entries.iter().map(|b| b.binding).collect::<Vec<_>>();
                    let mut order = vec![0; keys.len()];
                    let mut rows = entries.iter().map(|b| {
                        let (kind, slot, offset, length) = match b.resource {
                            BindingResource::Buffer(h, off, size) => (0, h.index, off, size),
                            BindingResource::Texture(h) => (1, h.index, 0, 0),
                            BindingResource::Sampler(h) => (2, h.index, 0, 0),
                        };
                        gm_resource_tables::GmBound {
                            binding: b.binding, kind, native: slot as u64, offset, length,
                        }
                    }).collect::<Vec<_>>();
                    assert!(gm_resource_tables::gm_resources_group(&mut rows, &keys, &mut order).unwrap());
                    let list = rows.iter().map(|row| {
                        let index = u32::try_from(row.native - 1).unwrap();
                        let resource = match row.kind {
                            0 => Bound::Buffer(r.buffer(index).clone(), row.offset as usize, row.length),
                            1 => Bound::Texture(r.view(index).clone()),
                            2 => Bound::Sampler(r.sampler(index).clone()),
                            _ => unreachable!(),
                        };
                        (row.binding, resource)
                    }).collect::<Vec<_>>();
