// Exercise the method verbatim on synthetic statistics that cannot be
// constructed cheaply by allocating whole columns at the overflow edges.
use exact_game_core::{CopyAudit, CopyFinding};
use exact_game_store::{Class, ColumnStats};
struct Columns(ColumnStats);
impl Columns {
    fn column_stats(&self) -> Vec<ColumnStats> {
        vec![self.0]
    }
}
include!(concat!(env!("TMPDIR"), "/audit.rs"));
pub fn record() {
    let mut cases = Vec::new();
    for live in [0, 1, 255, 256, 257] {
        for width in [0, 15, 16, 17] {
            for allocated in [3, 4, 5] {
                cases.push((512, live, allocated, width, 1, 2048, 16, 1));
            }
        }
    }
    for rows in [64, 512] {
        for (pages, copied, writes, subpages) in [
            (0, 2048, 16, 1),
            (1, 2048, 16, 0),
            (1, 2048, 0, 1),
            (1, 2047, 1, 1),
            (1, 2048, 17, 1),
            (1, 2049, 16, 1),
            (1, u64::MAX, 1, u64::MAX),
            (1, u64::MAX, u64::MAX, 2),
            (1, 2047, 16, 1),
            (1, 2048, 16, 1),
        ] {
            cases.push((rows, 1, 4, 16, pages, copied, writes, subpages));
        }
    }
    let wide = 1usize << 32;
    cases.extend([
        (wide+512, 1, 4, 16, 1, 2048, 16, 1),
        (512, wide, wide, 16, 1, 2048, 16, 1),
        (512, wide+1, 4, 16, 1, 2048, 16, 1),
        (512, 1, wide+1, wide+16, 1, 2048, 16, 1),
        (usize::MAX/4, 1, 4, 16, 1, 2048, 16, 1),
    ]);
    for (
        page_rows,
        live_rows,
        allocated_pages,
        row_bytes,
        pages_copied,
        bytes_copied,
        rows_written,
        copied_subpages_64,
    ) in cases
    {
        let col = ColumnStats {
            id: 0,
            name: "C",
            class: Class::Saved,
            page_rows,
            live_rows,
            allocated_pages,
            row_bytes,
            page_slots: allocated_pages,
            pages_copied,
            bytes_copied,
            rows_written,
            copied_subpages_64,
        };
        let audit = Columns(col).copy_audit();
        let mut mask = 0;
        for f in audit.findings {
            match f {
                CopyFinding::HighCopyAmplification { .. } => {
                    assert_eq!(mask, 0);
                    mask = 1;
                }
                CopyFinding::SparseColumn { .. } => mask |= 2,
            }
        }
        print!("audit");
        for n in [
            u64::try_from(page_rows).unwrap(),
            u64::try_from(live_rows).unwrap(),
            u64::try_from(allocated_pages).unwrap(),
            u64::try_from(row_bytes).unwrap(),
            pages_copied,
            bytes_copied,
            rows_written,
            copied_subpages_64,
            col.projected_64_row_bytes().unwrap_or_default(),
        ] {
            print!(" {} {}", n & 0xffff_ffff, n >> 32);
        }
        println!(
            " {} {} {mask}",
            col.copy_amplification().to_bits(),
            col.occupancy().to_bits()
        );
    }
}

// Call the pinned release Store's occupancy implementation via the
// unmodified copy_audit body. The caller mutes only the expected panic.
pub fn overflow() {
    let edge = 1usize << 32;
    for (page_rows, live_rows, allocated_pages) in [
        (edge - 1, 1, edge + 1),
        (edge, 1, edge),
        (edge, 0, edge),
        (usize::MAX, 1, 3),
        (usize::MAX, 1, 1 << 55),
    ] {
        let c = ColumnStats {
            id: 0, name: "C", class: Class::Saved, page_rows, live_rows,
            allocated_pages, row_bytes: 16, page_slots: 0, pages_copied: 0,
            bytes_copied: 0, rows_written: 0, copied_subpages_64: 0,
        };
        let overflow = match std::panic::catch_unwind(|| Columns(c).copy_audit()) {
            Ok(_) => false,
            Err(error) => {
                let message = error.downcast_ref::<&str>().copied()
                    .or_else(|| error.downcast_ref::<String>().map(String::as_str));
                assert_eq!(message, Some("attempt to multiply with overflow"));
                true
            }
        };
        println!("overflow {} {} {} {} {} {}", page_rows as u32, page_rows >> 32,
            live_rows, allocated_pages as u32, allocated_pages >> 32, overflow as u32);
    }
}
