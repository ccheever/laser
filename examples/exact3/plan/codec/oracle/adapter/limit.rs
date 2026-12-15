use exact_plan::{builder::PlanBuilder, table_id, CodeError, Plan, PlanError, RegionKind};
mod codec_k;

fn main() {
    let mut p = PlanBuilder::new(1, 2).finish().unwrap();
    let n = exact_plan::MAX_TABLE_ROWS as usize;
    p.list_maxima
        .resize_with(n, || exact_plan::ListMaximaRow { maximum: 27 });
    let mode = std::env::args().nth(1).unwrap();
    if mode == "fit" {
        let v = p.encode();
        assert_eq!(v, codec_k::image(&p, false).0);
        println!(
            "maximal encode, {} rows {} bytes matched",
            p.list_maxima.len(),
            v.len()
        );
        return;
    }
    p.list_maxima
        .push(exact_plan::ListMaximaRow { maximum: 30 });
    if mode == "rust" {
        let _ = p.encode();
    }
    if mode == "k" {
        let _ = codec_k::image(&p, false);
    }
    assert_eq!(mode, "structure");
    let v = p.structure();
    assert_eq!(v, codec_k::image(&p, true).0);
    println!(
        "overmaximum structure, {} rows {} bytes matched",
        p.list_maxima.len(),
        v.len()
    );
}
