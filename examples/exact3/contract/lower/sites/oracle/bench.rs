use std::hint::black_box;
use std::time::Instant;

#[derive(Clone, Copy, Default)]
struct Span([u32; 5]);
struct LowerError {
    id: &'static str,
    message: String,
    span: Span,
}
struct Sites {
    regions: Vec<u32>,
    region_spans: Vec<(Span, Span)>,
}
include!("check_regions.rs");

fn sample(k: bool, rows: &[Sites]) -> (u128, usize) {
    let mut dst = [0; 256];
    let mut sum = 0;
    let start = Instant::now();
    for i in 0..30000 {
        let row = black_box(&rows[i % rows.len()]);
        let n = black_box(5u64);
        let len = if k {
            let len = cl_ffi::cl_sites_check_regions(
                n,
                row.regions.len().try_into().unwrap(),
                row.region_spans.len().try_into().unwrap(),
                &mut dst,
            )
            .unwrap() as usize;
            black_box(&dst[..len]);
            len
        } else {
            match row.check_regions(n as usize, Span::default()) {
                Ok(()) => 0,
                Err(e) => {
                    let end = e.id.len() + e.message.len();
                    dst[..e.id.len()].copy_from_slice(e.id.as_bytes());
                    dst[e.id.len()..end].copy_from_slice(e.message.as_bytes());
                    black_box(&dst[..end]);
                    end
                }
            }
        };
        sum += len;
    }
    (start.elapsed().as_nanos(), sum)
}
fn main() {
    let rows = [(5, 5), (5, 4), (4, 5)].map(|(owners, spans)| Sites {
        regions: vec![0; owners],
        region_spans: vec![Default::default(); spans],
    });
    for row in &rows {
        let mut dst = [0; 256];
        let n = cl_ffi::cl_sites_check_regions(
            5,
            row.regions.len().try_into().unwrap(),
            row.region_spans.len().try_into().unwrap(),
            &mut dst,
        )
        .unwrap() as usize;
        let expected = row
            .check_regions(5, Span::default())
            .err()
            .map(|e| format!("{}{}", e.id, e.message))
            .unwrap_or_default();
        assert_eq!(&dst[..n], expected.as_bytes());
    }
    println!("round,rust_ns,k_ns,control_rust_ns,bytes");
    for i in 0..10 {
        let first = sample(i % 2 == 1, &rows);
        let second = sample(i % 2 == 0, &rows);
        let control = sample(false, &rows);
        assert_eq!(first.1, second.1);
        assert_eq!(first.1, control.1);
        let (r, k) = if i % 2 == 1 {
            (second, first)
        } else {
            (first, second)
        };
        if i != 0 {
            println!("{i},{},{},{},{}", r.0, k.0, control.0, r.1);
        }
    }
}
