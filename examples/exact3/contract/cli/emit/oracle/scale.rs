// F5. Reverse insertion forces every insertion in a sorted array to shift.
// Keep construction and all fixtures outside the measured interval.
fn scale() {
    use exact_plan::{TypeKind, builder::PlanBuilder};
    let base = contract::compile("component App\n  view\n    text \"test\"\n").unwrap();
    let names = Default::default();
    println!(
        "shapes,pair,rust_ns,k_integrated_ns,rust_section_ns,k_section_ns,input_bytes,output_bytes"
    );
    for count in [0, 500, 1000, 2000, 4000] {
        let mut builder = PlanBuilder::from_plan(base.clone());
        let mut ty = builder.primitive(TypeKind::Number);
        if count == 0 {
            // Untimed boundary case for the growing identifier scratch, deep
            // type walk and large field index. Keep field type independent.
            let fields: Vec<_> = (0..400).map(|i| format!("field{i}")).collect();
            let mut rows: Vec<_> = fields.iter().map(|s| (s.as_str(), ty)).collect();
            for _ in 0..300 {
                ty = builder.list(ty);
            }
            rows.push(("deep", ty));
            builder.record(&"A".repeat(100_000), &rows);
        } else {
            for i in (0..count).rev() {
                builder.record(&format!("S{i:05}"), &[("n", ty)]);
            }
        }
        let p = builder.finish().unwrap();
        let rows = project::project(&p, &[], None);
        let want = contract::rust(&p, &names).unwrap();
        assert!(want.contains("pub struct S00000") || count == 0);
        let stock = || assert_eq!(contract::rust(black_box(&p), &names).unwrap(), want);
        let full = || assert_eq!(emit(black_box(&p), 18, &[], None).unwrap(), want);
        let stripped = || assert_eq!(rust_section::rust(black_box(&p), &names).unwrap(), want);
        let section = || {
            let mut dst = vec![0; want.len() + 1];
            let n = k::cli_rust(black_box(&rows), &mut dst).unwrap();
            assert_eq!(n, dst.len() as i64);
            assert_eq!(dst[0], 0);
            assert_eq!(&dst[1..], want.as_bytes());
        };
        stock();
        full();
        stripped();
        section();
        if count == 0 {
            continue;
        }
        let time = |f: &dyn Fn()| {
            let start = Instant::now();
            f();
            start.elapsed().as_nanos()
        };
        for i in 0..12 {
            let (r, k, rs, ks) = if i % 2 == 0 {
                (time(&stock), time(&full), time(&stripped), time(&section))
            } else {
                let k = time(&full);
                let r = time(&stock);
                let ks = time(&section);
                (r, k, time(&stripped), ks)
            };
            println!(
                "{count},{i},{r},{k},{rs},{ks},{},{}",
                rows.len(),
                want.len() + 1
            );
        }
    }
}
