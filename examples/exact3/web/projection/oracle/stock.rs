// Link the actual unmodified package. The checked input file and page
// names follow root_document_head_cases in web/tests/root.rs.
mod adapter;
use std::fs;
use std::path::PathBuf;
fn main() {
    let tree=PathBuf::from(std::env::var_os("RUST_TREE").unwrap());
    let temp=PathBuf::from(std::env::var_os("STOCK_JOB").unwrap());
    let app=temp.join("app");
    let out=temp.join("site");
    fs::create_dir(&app).unwrap();
    fs::copy(tree.join("apps/hello/app.json"),app.join("app.json")).unwrap();
    fs::copy(tree.join("web/tests/root-head.contract"),app.join("app.contract")).unwrap();
    let result=exact_static_web::build(&exact_static_web::Build {
        app,out:out.clone(),development:false,fragment:None
    });
    assert_eq!(result.exit_code,0,"{:?}",result.findings);
    let mut count=0;
    for (name,title) in [("index.html","Home & room"),("detail/index.html","Deep <title>"),
                         ("empty/index.html","Hello"),("404.html","Missing")] {
        let page=fs::read_to_string(out.join(name)).unwrap();
        assert_eq!(page.matches("<title>").count(),1);
        let value=page.split_once("<title>").unwrap().1.split_once("</title>").unwrap().0;
        let k=adapter::escape(title);
        assert_eq!(k,value,"{name}: {title:?}");
        count+=1;
    }
    println!("{count}");
}
