use contract_lower::{Bound, Site, termination::Check};
use exact_plan::{Plan, RegionKind};
use std::path::Path;

include!("columns.rs");
include!("cases.rs");

include!("collection.rs");
include!("advice.rs");

fn main() {
    if std::env::args().nth(1).as_deref() == Some("paging") {
        println!("{}", exact_plan::collection::SERVED_PAGED_DIGEST);
        return;
    }
    let path = Path::new("fixture/app.contract");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    if std::env::args().nth(1).as_deref() == Some("advice") {
        return advice_vectors(path);
    }
    if std::env::args().len() > 1 {
        return collection_vectors(path);
    }
    for (index, source) in programs().iter().enumerate() {
        std::fs::write(path, source).unwrap();
        let plan = contract::compile_path(path).unwrap();
        let result = contract::check_termination(&plan, path).unwrap();
        let check = Check::new(&plan);
        let (bits, steps, instances, maxima) = columns(&plan, &check);
        let fields = [
            17,
            result.list_sites as u64,
            result.list_loops as u64,
            result.render_loops as u64,
            result.max_list_steps,
            result.max_render_rows,
            result.declared_maxima as u64,
            21,
        ];
        println!(
            "{index}\t{bits:?}\t{steps:?}\t{instances:?}\t{maxima:?}\t{}\t{fields:?}",
            check.iteration_sites()
        );
    }
}
