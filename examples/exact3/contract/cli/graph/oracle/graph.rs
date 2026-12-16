use std::fs;
use std::path::Path;

fn main() {
    let dir = Path::new("graph-fixtures");
    if dir.exists() {
        fs::remove_dir_all(dir).unwrap();
    }
    fs::create_dir_all(dir.join("strings")).unwrap();
    let root = dir.join("app.contract");
    let helper = dir.join("helper.contract");
    for name in ["zz.json","a.json",".json","foo.JSON","bb.json","skip.txt"] {
        fs::write(dir.join("strings").join(name),"{}").unwrap();
    }
    for (i,line) in [
        "",
        "use tag from \"./helper.contract\"\n",
        "use tag from \"./helper.contract\"\nuse tag from \"./helper.contract\"\n",
        "use tag from \"./app.contract\"\n",
        "use tag from \"./missing.contract\"\n",
        "use tag from \"./helper.contract\"\n",
        "bad syntax\n",
    ].iter().enumerate() {
        let text = format!("{line}component App\n  view\n    text \"ok\"\n");
        fs::write(&root, &text).unwrap();
        fs::write(&helper,if i==5 {"use App from \"./app.contract\"\nfn tag() -> number = 1\n"} else {"fn tag() -> number = 1\n"}).unwrap();
        let base=contract::source_graph_base(&root).unwrap();
        for design in [false,true] {
            let path=dir.join("missing.forma");
            let graph=base.tail_with_design(design.then_some(path.as_path()));
            let sources=graph.sources.iter().map(|s|s.path.file_name().unwrap().to_str().unwrap()).collect::<Vec<_>>();
            let errors=graph.errors.iter().map(|e|e.id.as_str()).collect::<Vec<_>>();
            let consulted=graph.consulted.iter().map(|p|p.file_name().unwrap().to_str().unwrap()).collect::<Vec<_>>();
            println!("{i}\t{design}\t{}\t{}\t{}\t{}",sources.join(","),consulted.join(","),errors.join(","),contract::plan_digest(text.as_bytes()));
        }
    }
}
