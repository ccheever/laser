use super::bytes;
use exact_fs::*;
use exact_grants::GrantSet;
use std::path::Path;
use std::sync::Arc;

pub fn cases() {
    for (i,(a,b)) in [
        ("/a/", "/a"), ("/a//b", "/a/b"), ("/a/./b", "/a/b"),
        ("/nonexistent_audit_a/", "/nonexistent_audit_a"),
        ("/a/b","/a/./b//c"), ("/a/b","/a/bb"), ("/a","/ab"),
        ("/","a"), (".","a"), ("./a","././a"), ("a/../b","b"),
        ("","/a"), ("../a","../a/b"), ("//a", "/a/."),
    ].into_iter().enumerate() {
        let expected = Path::new(b).starts_with(a);
        println!("pub fn test_efs_components_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn (efs_protect(refused: 0,role: 1,links: 1,spelt: {},real: b\"/other\",prefix: {},actual: b\"/different\")==2)=={expected}",
            bytes(b.as_bytes()),bytes(a.as_bytes()));
        if i < 4 {
            let mut roots=FsRoots { known_folder:Some(Arc::new(|_|Ok(std::path::PathBuf::from("/").into()))),..Default::default() };
            let _guard=roots.guard_known_folders(&GrantSet::none(), &[("desktop",b.into())], &[a.into()]).unwrap();
            let err=roots.known_folder.as_ref().unwrap()("desktop").err().unwrap();
            assert_eq!(err.raw_os_error(),Some(13),"{a:?} {b:?}");
        }
    }
}
