        let columns=self.column_stats();
        let mut findings=Vec::new();
        for c in &columns {
            let mut metric=[0;3];
            let mask=crate::kv::gc_sim_copy_audit(c.page_rows.try_into().unwrap(),
                c.live_rows.try_into().unwrap(), c.allocated_pages.try_into().unwrap(),
                c.row_bytes as u64,c.pages_copied,c.bytes_copied,c.rows_written,
                c.copied_subpages_64,&mut metric).unwrap();
            if mask&1 != 0 {
                findings.push(CopyFinding::HighCopyAmplification{component:c.name,
                    bytes_copied:c.bytes_copied,projected_64_row_bytes:metric[0],
                    amplification:f32::from_bits(metric[1] as u32)});
            }
            if mask&2 != 0 {
                findings.push(CopyFinding::SparseColumn{component:c.name,live_rows:c.live_rows,
                    allocated_pages:c.allocated_pages,occupancy:f32::from_bits(metric[2] as u32),
                    row_bytes:c.row_bytes});
            }
        }
        CopyAudit{columns,findings}
