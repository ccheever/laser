        let columns=self.column_stats();
        let mut findings=Vec::new();
        for batch in columns.chunks(256) {
            let mut rows=[crate::kv::GcViewsColumn::default();256];
            for (row,c) in rows.iter_mut().zip(batch) {
                *row=crate::kv::GcViewsColumn{
                    rows:c.page_rows as u64,live:c.live_rows as u64,allocated:c.allocated_pages as u64,
                    width:c.row_bytes as u64,pages:c.pages_copied,copied:c.bytes_copied,
                    writes:c.rows_written,subpages:c.copied_subpages_64,
                };
            }
            let mut a=crate::kv::GcViewsAdvice::default();
            loop {
                let tag=crate::kv::gc_views_advice(&mut a,&rows[..batch.len()]).unwrap();
                findings.push(match tag {
                    0=>break,
                    1=>CopyFinding::HighCopyAmplification{component:batch[a.index as usize].name,
                        bytes_copied:a.copied,projected_64_row_bytes:a.projected,
                        amplification:f32::from_bits(a.amplification)},
                    2=>CopyFinding::SparseColumn{component:batch[a.index as usize].name,
                        live_rows:a.live as usize,allocated_pages:a.allocated as usize,
                        occupancy:f32::from_bits(a.occupancy),row_bytes:a.width as usize},
                    8=>panic!("attempt to multiply with overflow"),
                    _=>unreachable!(),
                });
            }
        }
        CopyAudit{columns,findings}
