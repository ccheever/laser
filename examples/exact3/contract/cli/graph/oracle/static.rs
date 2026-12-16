use std::fs;
use std::path::Path;

fn main() {
    let dir = Path::new("data-root");
    if dir.exists() {
        fs::remove_dir_all(dir).unwrap();
    }
    fs::create_dir_all(dir.join("sub")).unwrap();
    let path = dir.join("app.contract");
    fs::write(dir.join("one.json"), "[1,2]").unwrap();
    fs::write(dir.join("one.md"), "text").unwrap();
    fs::write(dir.join("bad.txt"), [0xff]).unwrap();
    fs::write(dir.join("one.txt"), "").unwrap();
    fs::write(dir.join(".txt"), "hidden").unwrap();
    fs::write(dir.join("..txt"), "hidden").unwrap();
    fs::write("outside.txt", "").unwrap();
    #[cfg(unix)]
    for (target, link) in [("one.json","alias.md"),("one.md","alias.txt"),(".txt","odd.md")] {
        std::os::unix::fs::symlink(target,dir.join(link)).unwrap();
    }
    for spec in ["x","a.md","./","../","./one.json","./one.md","./one.txt","./bad.txt",
        "./sub/../one.txt","./sub/./one.txt","./sub//one.md","./x.dat","./one.md?","./x#y.md",
        "./.txt","./..txt","./missing.md","../outside.txt","./alias.md","./alias.txt","./odd.md",
        "./one.MD","./../data-root/one.txt","./one.txt/","./one.txt/.","./.../x.md"] {
        let source = format!("data item: string from \"{spec}\"\ncomponent App\n  view\n    text item\n");
        fs::write(&path,&source).unwrap();
        let g=contract::source_graph(&path);
        let id=g.errors.first().map_or("ok",|e| e.id.as_str());
        assert!(g.errors.len()<=1 && (id=="ok" || id.starts_with("data-")), "{spec} {:?}",g.errors);
        println!("{spec}\t{id}\t{}\t{}",g.sources.len(),g.consulted.len());
    }
    let src = "data v: string = \"hi\"\ndata t: string from \"./one.txt\"\ncomponent App\n  view\n    text t\n";
    let error = contract::compile(src).unwrap_err();
    assert_eq!(error.id, "data-unresolved-path");
    println!("raw\t{}\t{}\t{}",error.id,error.span.line,error.message);
}
