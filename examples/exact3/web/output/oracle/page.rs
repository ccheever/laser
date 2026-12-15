use exact_static_web::sanitize;
use sha2::{Digest,Sha256};
mod projection {pub(crate) use crate::escape;}
mod window_mode {include!("attribute.rs");}
struct Page {
    root_mode:String, html:String, activation:String, shape_data:String, host_head:String,
    head:Head, hero_preloads:Vec<String>, request_head:Request,
}
struct Head {title:Option<String>,description:Option<String>}
struct Request {html:String,preconnect:String}
include!("document.rs");

fn output_vectors(){
    for name in ["","A","Z","aA_z09","assets/É.png","assets/e\u{301}.png","Å","Å","ẞ","ß","µ","μ","ς","σ","K","é/bar","İ","ﬃ","가","각","힣","\u{345}\u{300}","\u{301}\u{327}","𐐀"]{
        println!("fold {} {}",hex(name.as_bytes()),hex(folded(name).as_bytes()));
    }
    for needed in [false,true]{
        for tabs in [false,true]{
            println!("script {needed} {tabs} {}",hex(covering_script_if(needed,tabs).as_bytes()));
        }
        println!("css {needed} {}",hex(covering_css(needed).as_bytes()));
    }
    for text in ["","a","dark light","☀","home and the other route render the same HTML","different route bytes","<html><body>dev page A</body></html>","<html><body>dev page B</body></html>"]{
        let mut style=String::new();
        append_scheme(&mut style,text);
        println!("scheme {} {}",hex(text.as_bytes()),hex(style.as_bytes()));
        println!("sheet {} {}",hex(text.as_bytes()),hex(document_sheet(text).as_bytes()));
        println!("sha {} {}",hex(text.as_bytes()),hex(format!("{:x}",Sha256::digest(text)).as_bytes()));
    }
    for bits in 0..16 {
        let launch=if bits&8!=0{"<launch>"}else{""};
        let page=Page{
            root_mode:if bits&4!=0{"day&night".into()}else{String::new()},
            html:"<main>shapeact".into(),activation:"act".into(),shape_data:"shape".into(),host_head:"host".into(),
            head:Head{title:(bits&1!=0).then(||"X<y".into()),description:(bits&2!=0).then(||"'a>b'".into())},
            request_head:Request{html:launch.into(),preconnect:"pre".into()},
            hero_preloads:if bits&1!=0{vec!["a&b".into(),"c".into()]}else{vec![]},
        };
        let s=["a&b","X<y","e\"n","'a>b'","order","</STYLE><!--",",foo","pre","host",&page.root_mode,&page.html,launch];
        let doc=open_document(s[0],s[2],&page,(s[4],s[5]),s[6],bits&4!=0);
        let mut data=String::new();
        let mut ends=vec![0];
        for part in s.into_iter().chain(page.hero_preloads.iter().map(String::as_str)){
            data.push_str(part);
            ends.push(data.len());
        }
        println!("document {} {} {} {}",bits&7,hex(data.as_bytes()),ends.iter().map(usize::to_string).collect::<Vec<_>>().join(","),hex(doc.as_bytes()));
    }
}
