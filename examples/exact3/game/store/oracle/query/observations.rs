use super::emit;

fn append(hash: u64, start: u32, n: usize, primary: bool) -> u64 {
    hash.wrapping_mul(1_048_583)
        .wrapping_add(((start as u64) << 11) | (n as u64) << 1 | primary as u64)
}

#[allow(unused_imports)]
mod fallback {
    include!(env!("STORE_FALLBACK"));

    pub fn trace() {
        for rows in [64, 512] {
            for shape in 0..4 {
                for fault in 0..3 {
                    let mut s = store(rows);
                    for i in 0..rows as u32 {
                        let e = s.spawn(());
                        if shape == 3 || i % 11 != 0 {
                            s.insert(e, Source(1000 + i));
                        }
                        if shape == 1 && i % 3 == 0 && i % 11 != 0
                            || shape == 2
                            || shape == 3 && (15..93).contains(&i)
                        {
                            s.insert(e, DerivedVal(2000 + i));
                        }
                        if i % 5 != 2 || shape == 3 {
                            s.insert(e, Tag(i));
                        }
                    }
                    if fault == 1 {
                        s.work().inject(Fault::MatchDropsRow);
                    }
                    if fault == 2 {
                        s.work().inject(Fault::InspectEveryRow);
                    }
                    for without in [false, true] {
                        let q = s.query::<&DerivedVal>();
                        let mut q = if without {
                            q.without::<Tag>()
                        } else {
                            q.with::<Tag>()
                        };
                        s.work().reset();
                        let mut found = [0u64; 8];
                        for (e, _) in q.iter() {
                            found[e.index as usize / 64] |= 1 << (e.index % 64);
                        }
                        let c = s.work().counters();
                        let mut hash = 0;
                        q.for_each_run(|first, values| {
                            hash = super::append(hash, first, values.len(), values[0].0 >= 2000);
                        });
                        drop(q);
                        let mut record = vec![
                            rows as u64,
                            without as u64,
                            fault,
                            c.words_inspected(),
                            c.rows_inspected(),
                            hash,
                        ];
                        for i in [1, 0, 2] {
                            for w in 0..8 {
                                record.push(if w < rows / 64 {
                                    s.columns()[i].page_word(0, w)
                                } else {
                                    0
                                });
                            }
                        }
                        record.extend(found);
                        super::emit("query", &record);
                    }
                }
            }
        }
    }
}

#[allow(unused_imports)]
mod dense {
    include!(env!("STORE_DENSE"));

    pub fn trace() {
        for layout in LAYOUTS {
            let s = layout.make();
            let mut seen = vec![0; (layout.n as usize).div_ceil(layout.rows)];
            s.query::<(&B, &A, &C)>().for_each_run(|first, (b, _, _)| {
                let page = first as usize / layout.rows;
                seen[page] = super::append(seen[page], first % layout.rows as u32, b.len(), true);
            });
            for (page, hash) in seen.into_iter().enumerate() {
                let mut record = vec![layout.rows as u64, hash];
                for w in 0..8 {
                    for col in &s.columns()[..3] {
                        record.push(if w < layout.rows / 64 {
                            col.page_word(page, w)
                        } else {
                            0
                        });
                    }
                }
                super::emit("dense", &record);
            }
        }
    }
}

pub fn trace() {
    fallback::trace();
    dense::trace();
    for rows in [64, 512] {
        let s = super::store(rows, 700);
        for seed in [0, 1, 7, u64::MAX] {
            s.work().permute(Some(seed));
            let order: Vec<_> = s
                .query::<&super::Place>()
                .iter()
                .map(|(e, _)| e.index)
                .collect();
            for pair in order.windows(2).step_by(31) {
                emit(
                    "permute",
                    &[
                        rows.trailing_zeros() as u64,
                        seed,
                        pair[0] as u64,
                        pair[1] as u64,
                    ],
                );
            }
        }
    }
}
