mod adapter {
    pub(crate) use crate::k;
    use crate::pack;
    include!("recipe.rs");
    pub(crate) fn render(f:impl Fn(&mut [u8])->Result<u64,k::LaserError>)->String{
        let mut buf=vec![0;f(&mut []).unwrap() as usize];
        assert_eq!(f(&mut buf).unwrap(),buf.len() as u64);
        String::from_utf8(buf).unwrap()
    }
    pub(crate) fn sha(data:&[u8])->String {render(|dst|k::mac_sha256(data,dst))}
}
mod kreader {
    use exact_plan::{BindingKind,Plan};
    use exact_schema::{NodeType,PropId};
    use std::{fs,path::Path};
    include!("literal.rs");
    include!("documents.rs");
}

fn compare_web(){
    use std::fs;
    let app=Path::new("web-input");
    fs::create_dir(app).unwrap();
    fs::write(app.join("article.html"),"hello\n🌳").unwrap();
    fs::write(app.join("bytes.html"),[255]).unwrap();
    fs::create_dir(app.join("folder.htm")).unwrap();
    fs::write("outside.html","other").unwrap();
    std::os::unix::fs::symlink("../outside.html",app.join("link.html")).unwrap();
    let mut n=0;
    for attrs in [r#""article.html" sandbox="""#,r#""article.html""#,r#""article.html" sandbox="bad""#,
        r#""article.html" sandbox="" apple.allowsMagnification=true"#,r#""https://example.org" partition="work""#,
        r#""app:/./article.html" sandbox="""#,r#""data:text/html,Hello" sandbox="""#,
        r#""link.html" sandbox="""#,r#""absent.html" sandbox="""#,r#""folder.htm" sandbox="""#,
        r#""bytes.html" sandbox="""#,r#""../outside.html" sandbox="""#,""]{
        let source=if attrs.is_empty(){"component App:\n  view:\n    text \"Hello\"\n".to_owned()}
            else{format!("component App:\n  view:\n    iframe {attrs} width=480\n")};
        let plan=contract::compile(&source).unwrap();
        assert_eq!(reader::selected(&plan),kreader::selected(&plan));
        for (root,origin,delivery) in [(app,false,false),(app,true,false),(app,false,true),(Path::new("nowhere"),true,false)]{
            if delivery {fs::write(app.join("delivery.json"),"").unwrap()}
            let expected=reader::documents(&plan,root,origin);
            assert_eq!(expected,kreader::documents(&plan,root,origin),"{attrs} {root:?} {origin} {delivery}");
            if delivery {fs::remove_file(app.join("delivery.json")).unwrap()}
            n+=1;
        }
    }
    let rows=vec![(1,"first".to_owned()),(usize::MAX,"last".into()),(1,"again".into())];
    for (dir,write) in [("stock-bundle",reader::bundle as fn(&[(usize,String)],&Path)->Result<(),String>),
                         ("k-bundle",kreader::bundle)]{
        write(&[],Path::new(dir)).unwrap();
        write(&rows,Path::new(dir)).unwrap();
        assert!(write(&rows,Path::new("outside.html")).is_err());
    }
    for (key,_) in rows{
        let read=|dir:&str|fs::read(Path::new(dir).join(format!("WebViews/{key}.html"))).unwrap();
        assert_eq!(read("stock-bundle"),read("k-bundle"));n+=1
    }
    fs::write("web_count",n.to_string()).unwrap();
}
