// The ABI deliberately changes one returned byte after a real K call.
// A forwarding body that returns its Rust answer will miss this change.
#[test]
fn challenge_outputs(){
    use super::{bridge,calls,views};
    use bridge::ffi::CHALLENGE;
    let tmp=tempfile::tempdir().unwrap();
    fixture::create(tmp.path(),"macos");
    let schema=local::load(tmp.path(),"local/first",Target::Macos).unwrap();
    let mut package=super::local::Packages::default();
    package.routes.insert("orders".into(),"/orders/%s".into());
    let mut verified=Vec::new();
    for name in ["at_packages_route_source","at_packages_url_schemes","at_packages_pump",
                 "at_packages_registry","at_packages_views","at_packages_adapter"]{
        let render=||{
            let mut s=String::new();
            match name{
                "at_packages_route_source"=>s=package.route_source(true,None).unwrap(),
                "at_packages_url_schemes"=>s=package.url_schemes().join(" "),
                "at_packages_pump"=>calls::pump(true,true,true,&mut s),
                "at_packages_registry"=>calls::registry(&[],"",false,&mut s),
                "at_packages_views"=>views::emit(&schema,"LocalFirst","First",&mut s),
                _=>calls::adapter(&schema,"LocalFirst","First",&mut s),
            }
            s
        };
        let reference=render();
        assert!(!reference.is_empty(),"{name}");
        CHALLENGE.with(|sel|sel.set(name));
        let marked=render();
        CHALLENGE.with(|sel|sel.set(""));
        assert_ne!(reference,marked,"adapter discarded the result of {name}");
        assert_eq!(render(),reference);
        verified.push(name);
    }
    assert!(bridge::write(|_|Ok(-9223372036854775807)).is_err());
    assert!(bridge::write(|_|Ok(i64::MIN)).is_err());
    assert!(bridge::write(|_|Ok(-4294967296)).is_err());
    std::fs::write(Path::new(env!("AT_WORK")).join("challenged"),verified.join("\n")).unwrap();
}
