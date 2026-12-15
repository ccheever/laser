        let columns=self.column_stats();
        let mut findings=Vec::new();
        // Slice loans have u32 lengths. Keep the staging area independent
        // of the number of registered components.
        for batch in columns.chunks(256) {
            let mut input=[0u64;2048];
            let mut output=[0u64;2048];
            for (row,c) in input.chunks_exact_mut(8).zip(batch){
                row.copy_from_slice(&[c.page_rows as u64,c.live_rows as u64,
                    c.allocated_pages as u64,c.row_bytes as u64,c.pages_copied,
                    c.bytes_copied,c.rows_written,c.copied_subpages_64]);
            }
            let n=crate::kv::gc_views_findings(&input[..batch.len()*8],&mut output).unwrap();
            for row in output[..n as usize*4].chunks_exact(4){
                let c=&batch[row[0] as usize];
                let ratio=f32::from_bits(row[3] as u32);
                findings.push(match row[1] {
                    1=>CopyFinding::HighCopyAmplification{component:c.name,
                        bytes_copied:c.bytes_copied,projected_64_row_bytes:row[2],
                        amplification:ratio},
                    2=>CopyFinding::SparseColumn{component:c.name,live_rows:c.live_rows,
                        allocated_pages:c.allocated_pages,occupancy:ratio,row_bytes:c.row_bytes},
                    _=>unreachable!(),
                });
            }
        }
        CopyAudit{columns,findings}
