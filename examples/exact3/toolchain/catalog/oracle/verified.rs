use super::*;
use catalog::CatalogPage;
include!("reference_verified.rs");

pub fn compare(x: u64, count: usize, full: bool) -> bool {
    let mut pages = Vec::new();
    for page in 0..count {
        let n = if full { 64 } else { 1 + (x >> (page * 3)) as usize % 4 };
        let mut rows = Vec::new();
        for i in 0..n {
            let bits = x.rotate_left((page * 5 + i) as u32);
            let id = page * 64 + i;
            rows.push(CatalogReleasePin {
                sequence: match bits % 13 {
                    0 => u64::MAX,
                    1 => (1u64 << 32) + 2,
                    _ => bits % 5,
                },
                signed_at: id as u64,
                commit: String::new(),
                version: None,
                record_sha256: String::new(),
                core_sha256: String::new(),
                core_bytes: 1,
                parts: Default::default(),
                status: CatalogReleaseStatus::Active,
            });
        }
        pages.push(CatalogPage {
            domain: format!("d{page}"),
            channel: "c".into(),
            target: "t".into(),
            head_sequence: Some(x),
            head_targets_sha256: Some([0; 32]),
            min_sequence: 1,
            max_sequence: x,
            issued_at: x.wrapping_add(page as u64),
            expires_at: !x,
            prev_page_sha256: (page + 1 < count || x & 128 != 0).then(String::new),
            rows,
        });
    }
    let expected = original(&pages, !x, x, "h".into()).unwrap();
    let result = driver::verified(&pages, !x, x, "h".into());
    assert_eq!(result, expected, "page sort {x}");
    result.has_more_pages
}
