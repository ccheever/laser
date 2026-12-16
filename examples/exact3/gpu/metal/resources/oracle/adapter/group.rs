                            let (kind, slot, start, bytes) = match b.resource {
                                BindingResource::Buffer(h, off, size) => (0, h.index, off, size),
                                BindingResource::Texture(h) => (1, h.index, 0, 0),
                                BindingResource::Sampler(h) => (2, h.index, 0, 0),
                            };
                            let mut row = gm_resources::GmBound::default();
                            let index = gm_resources::gm_resources_bound(
                                &mut row, b.binding, kind, slot, start, bytes,
                            ).unwrap();
                            let resource = match row.kind {
                                0 => Bound::Buffer(r.buffer(index).clone(), row.offset as usize, row.length),
                                1 => Bound::Texture(r.view(index).clone()),
                                2 => Bound::Sampler(r.sampler(index).clone()),
                                _ => unreachable!(),
                            };
                            (row.binding, resource)
