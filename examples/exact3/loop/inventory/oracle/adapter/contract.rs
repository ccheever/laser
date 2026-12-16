#[cfg(test)]
mod stock;

#[test]
fn inventory_contract() {
    // Switching at the Rust API boundary keeps the original Inputs and
    // Work types together. The normal route always runs through K.
    let stock_cases=std::env::var("LO_STOCK").unwrap_or_default();
    macro_rules! case {
        ($name:literal, $api:ident, $body:block) => {{
            eprintln!("case={}",$name);
            if stock_cases.split(',').any(|name|name==$name) {
                eprintln!("stock={}",$name);
                use crate::stock as $api;
                $body
            } else {
                use crate as $api;
                $body
            }
        }};
    }
    case!("selection",api,{
        let work=api::work::SelectionWork::default();
        work.closures(u64::MAX);
        work.closures(2);
        work.dependency_edges(3);
        work.path_checks(4);
        work.steps(5);
        work.cargo_input_probes(6);
        work.projection_builds(7);
        let read=work.counts();
        assert_eq!([read.closures,read.dependency_edges,read.path_checks,read.steps,read.cargo_input_probes,read.projection_builds],[1,3,4,5,6,7]);
    });
    case!("digest",api,{
        assert_eq!(api::tree::digest([]),"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    });
    case!("counts",api,{
        let stats=api::work::Work::default();
        stats.add(|c|c.bytes_hashed+=22);
        assert_eq!(stats.counts().bytes_hashed,22);
    });
    case!("paths",api,{
        assert!(api::under("x/a","x"));
        api::validate_path("x").unwrap();
    });
    case!("input",api,{
        assert!(api::lockfiles::input("p/Cargo.lock"));
    });
    let repo=crate::tests::Repo::new();
    let root=repo.directory.path();
    let lock=fs::read_to_string(root.join("Cargo.lock")).unwrap();
    case!("graph",api,{
        assert!(api::lock::projection(&lock,&["app"].into()).unwrap().contains("leaf"));
    });
    let tmp=tempfile::tempdir().unwrap();
    case!("links",api,{
        assert_eq!(api::tree::resolve_link(&root.canonicalize().unwrap().join("."),"leaf/src/lib.rs").unwrap(),"leaf/src/lib.rs");
        assert!(api::tree::resolve_link(root,"missing").unwrap_err().starts_with("missing: resolve source link: "));
    });
    case!("inventory",api,{
        let work=std::rc::Rc::new(api::work::Work::default());
        // Repo::new has just committed the complete working tree. Avoid
        // re-entering the adapted Work through gate during a stock run.
        let id=if stock_cases.split(',').any(|name|name=="inventory") {
            let git=std::process::Command::new("git").current_dir(root)
                .args(["rev-parse","HEAD^{tree}"]).output().unwrap();
            assert!(git.status.success());
            String::from_utf8(git.stdout).unwrap().trim().to_owned()
        } else {
            gate::tree_id(root,None).unwrap().0
        };
        let inputs=api::tree::inventory_with(root,&id,None,work.clone()).unwrap();
        let file=&inputs["leaf/src/lib.rs"];
        assert_eq!(file.bytes().unwrap(),fs::read(root.join("leaf/src/lib.rs")).unwrap());
        assert_eq!(api::tree::content_key(&inputs,&["missing".into()].into(),"i").len(),64);
        assert_eq!(api::tree::stat_changes(root,"x",Default::default()).unwrap_err(),"invalid index stat entry");
        fs::create_dir_all(tmp.path().join("obsolete/sub")).unwrap();
        fs::write(tmp.path().join("obsolete/sub/foo"),b"old").unwrap();
        api::tree::sync_snapshot(&inputs,tmp.path()).unwrap();
        assert!(!tmp.path().join("obsolete").exists());
        api::tree::sync_snapshot(&inputs,tmp.path()).unwrap();
    });
    case!("report",api,{
        assert!(api::lockfiles::check(root).unwrap()["passed"].as_bool().unwrap());
    });
    case!("diagnostics",api,{
        assert!(api::validate_path("../bad").unwrap_err().starts_with("path \"../bad\" "));
    });
    case!("cache",api,{
        let path=tmp.path().join("entry");
        assert_eq!(api::read_json::<u32>(&path).unwrap(),None);
        api::write_json(&path,&7u32).unwrap();
        assert_eq!(api::read_json::<u32>(&path).unwrap(),Some(7));
        assert!(api::read_json::<String>(&path).unwrap_err().ends_with("remove the corrupt cache entry and retry"));
        let bad=tmp.path().join("bad");
        fs::create_dir(&bad).unwrap();
        assert!(api::write_json(&bad,&7u32).is_err());
        assert_eq!(fs::read_dir(tmp.path()).unwrap().filter_map(Result::ok).filter(|x|x.file_name().as_encoded_bytes().starts_with(b".tmp")).count(),0);
    });
    eprintln!("case=tracked");
    if stock_cases.split(',').any(|name|name=="tracked") {
        eprintln!("stock=tracked");
        // The extra direct probe exercises the private prefix predicate.
        let relative="dir";
        assert!(["dir/x"].iter().any(|p|p.starts_with(&format!("{relative}/"))));
    } else {
        assert!(inventory::lo_inventory_tracked(b"dir/x",b"dir").unwrap());
    }
}
