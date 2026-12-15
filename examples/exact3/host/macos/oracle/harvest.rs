use exact_macos::MacosAppConfig;
include!("names.rs");
include!("emit.rs");
include!("links.rs");
include!("private.rs");
include!("config_cases.rs");
include!("extra.rs");

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|x| format!("{x:02x}")).collect()
}

mod generated;
include!("web_cases.rs");
include!("publish_cases.rs");
include!("pack_effects.rs");
fn main() {
    if std::env::args().nth(2).is_some(){generated::compare();return}
    let dir = std::env::args().nth(1).unwrap();
    links();
    compare_web();
    compare_publication();
    compare_packs();
    projection::compare(Path::new(&dir));
    config_cases();
    permission_cases();
    stock::collect();
    emit_cases(&mut std::fs::File::create("emit.tsv").unwrap());
    for slug in names(Path::new(&dir)) {
        let config = MacosAppConfig::defaults_for(&slug);
        println!("{}\t{}", hex(slug.as_bytes()), hex(config.executable_name().as_bytes()));
    }
}

mod projection {
    use super::*;
    fn note(_: &str) {}
    fn render(f:impl Fn(&mut [u8])->Result<u64,k::LaserError>)->String{
        let mut buf=vec![0;f(&mut []).unwrap() as usize];
        assert_eq!(f(&mut buf).unwrap(),buf.len() as u64);
        String::from_utf8(buf).unwrap()
    }
    include!("queries.rs");

    pub(super) fn compare(dir:&Path){
        assert_eq!(macos_target_triple(),select::macos_target_triple());
        for minimum in ["","14.0","26.1","α"] {
            assert_eq!(swift_target_triple(minimum),select::swift_target_triple(minimum));
        }
        let worker=std::fs::read_to_string(dir.join("tests/worker.rs")).unwrap();
        let case=worker.split_once("fn only_virtualized_local_lists_select_the_worker_without_a_store()").unwrap().1;
        let source=case.split_once("let source = r#\"").unwrap().1.split_once("\"#;").unwrap().0;
        let cases=case.split_once("for (weight, needs_faces) in [").unwrap().1.split_once("] {").unwrap().0;
        let mut count=0;
        for entry in cases.lines().filter_map(|line|line.trim().strip_prefix("(\"")) {
            let weight=entry.split_once("\"").unwrap().0;
            let weighted=source.replace("text `Row ${i}`",&format!("text `Row ${{i}}` font-weight={weight}"));
            let plan=contract::compile(&weighted).unwrap();
            let cfg=MacosAppConfig::defaults_for("LocalList");
            let selected=select::select_for_plan(&plan,&cfg,true);
            assert_eq!(worker_font_weights(&plan),selected.worker_font_weights,"{weight}");
            assert_eq!(app_sources(&plan),exact_core_plan::app_sources(&plan));
            assert_eq!(has_app_sources(&plan),exact_core_plan::has_app_sources(&plan));
            count+=1;
        }
        assert_eq!(count,7);
        std::fs::write("worker_count",count.to_string()).unwrap();
    }
}
