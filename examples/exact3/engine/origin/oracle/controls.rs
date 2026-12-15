fn main() {
    for (i, file) in std::env::args_os().skip(1).enumerate() {
        let plan=contract::compile_path(std::path::Path::new(&file)).unwrap();
        std::fs::write(format!("plan-{i}"),plan.encode()).unwrap();
    }
}
