                        0 => {}
                        _ => unreachable!("unknown field status"),
                    }
                }
                for (m, slot) in fields.iter().zip(slots) {
                    self.spanned(m.tag, out, |me, out| match slot {
                        u32::MAX => me.missing(v.at, path, short, m),
                        0xffff_fffe => me.put(out, &m.default),
                        w => me.field(m, &written[w as usize].1, path, out),
                    });
                }
