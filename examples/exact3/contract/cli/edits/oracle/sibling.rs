use serde_json::json;
use std::collections::BTreeMap;
mod sources {pub struct UseLine {pub line:Option<u32>,pub text:String}}
struct Error {id:String,message:String}
#[derive(Clone)]
struct Name {name:String,alias:Option<String>}
struct Span {line:u32}
struct Import {path:String,names:Vec<Name>,span:Span}
#[derive(Default)]
struct File {
    name:String,uses:Vec<Import>,components:Vec<Name>,shapes:Vec<Name>,enums:Vec<Name>,
    styles:Vec<Name>,fns:Vec<Name>,sources:Vec<Name>,enum_vocabs:BTreeMap<String,()>,
}
impl File { fn vnext(&self)->Option<&Self>{Some(self)} }
include!("sibling_original.rs");
fn case(seed:u32) {
    let ids=["type-unknown-component","type-unknown-type","type-unknown-shape","type-unknown-style","lower-unknown-style",
             "type-unknown-fn","type-unknown-call","type-unknown-ident","type-unknown-name","other"];
    let msg=["unknown component `X`","unknown type `X`","unknown shape `X`","unknown style `X`","unknown function `X`","unknown name `X`","`X`","`x` unknown type `X`","``","empty","unknown name `X","unknown component `Xunknown component `Y`"];
    let error=Error{id:ids[seed as usize%ids.len()].to_owned(),message:msg[seed as usize%msg.len()].to_owned()};
    let result=query(&error);
    let (k,t)=result.unwrap_or(("",String::new()));
    let tag=match k{"component"=>1,"type"=>2,"style"=>3,"any"=>4,_=>0};
    let sym=format!("X{seed}");
    let file_name=format!("a{seed}.contract");
    let mut files=vec![];
    let mut bytes=String::new();
    let mut rows=Vec::new();
    let mut indices=Vec::new();
    let mut push=|tag:u32,s:&str|{
        if tag==0 {indices.push(rows.len()/3+1)}
        rows.extend([tag,bytes.len()as u32,s.len()as u32]);bytes.push_str(s);
    };
    let name=Name{name:sym.clone(),alias:None};
    for i in 0..3 {
        let mut file=File{name:format!("{i}.contract"),..Default::default()};
        push(0,&file.name);
        if i==2 && seed%3==0 {
            push(6,"./root.contract");
            file.uses.push(Import{path:"./root.contract".into(),names:vec![],span:Span{line:1}});
        }
        if i==0 || i==1 && seed%4!=0 {push(4,"other"); file.fns.push(Name{name:"other".into(),alias:None});}
        else{
            let class=1+(seed/3+i)%5;
            push(class,&sym);
            match class {
                1=>file.components.push(name.clone()),2=>file.shapes.push(name.clone()),
                3=>file.styles.push(name.clone()),4=>file.fns.push(name.clone()),
                _=>{file.enum_vocabs.insert(sym.clone(),());}
            }
        }
        files.push(file);
    }
    let kind=["component","type","style","any"][(seed%4)as usize];
    let choice=select(&files,kind,sym.clone(),"root.contract".into()).map_or(0,|f|indices[files.iter().position(|x|x.name==f).unwrap()]);
    let mut parsed=File::default();
    let mut data=String::new();
    let mut imports=vec![];
    let mut part=|tag:u32,s:&str|{imports.extend([tag,data.len()as u32,s.len()as u32]);data.push_str(s);};
    for i in 0..3 {
        let path=if i==1 && seed%4!=0 {format!("./{file_name}")}else{"./other.contract".into()};
        part(i+1,&path);
        let mut names=Vec::new();
        for j in 0..=seed%3 {
            let n=if j==0 && seed%2!=0 {sym.clone()}else{format!("B{j}")};
            let alias=(seed%5==0).then(||"Alias".to_owned());
            part(0,&n);
            if let Some(a)=&alias {part(u32::MAX,a)}
            names.push(Name{name:n,alias});
        }
        parsed.uses.push(Import{path,names,span:Span{line:i+1}});
    }
    let output=line(std::slice::from_ref(&file_name),Some(parsed),sym.clone());
    let retired=["syntax-list-type","syntax-method-form","syntax-view-keyword","syntax-else-keyword","syntax-match-default","other"][(seed%6)as usize];
    let want=contract_syntax::migrate::is_retired(retired);
    #[cfg(not(generated))]
    println!("{}",json!([error.id,error.message,tag,t,sym,file_name,seed%4+1,bytes,rows,choice,data,imports,output.line.unwrap_or(0),output.text,retired,want]));
    #[cfg(generated)] {
        use cli_k::sibling::*;
        let mut span=[0;2];
        assert_eq!(cli_sibling_query(error.id.as_bytes(),error.message.as_bytes(),&mut span).unwrap(),tag);
        if tag>0 {assert_eq!(&error.message[span[0]as usize..span[1]as usize],t);}
        assert_eq!(cli_sibling_select((seed%4+1)as i32,sym.as_bytes(),b"root.contract",bytes.as_bytes(),&rows).unwrap(),choice as i64);
        let mut dst=[0;160];
        let mut line=[0];
        let n=cli_sibling_line(sym.as_bytes(),file_name.as_bytes(),data.as_bytes(),&imports,&mut line,&mut dst).unwrap();
        assert_eq!(line[0],output.line.unwrap_or(0));
        assert_eq!(&dst[..n as usize],output.text.as_bytes());
        assert_eq!(cli_retired(retired.as_bytes()).unwrap(),want);
    }
}
fn main(){
    #[cfg(not(generated))]
    for i in 0..48 {case(i);}
    #[cfg(generated)] {
        let count=std::env::args().nth(1).unwrap().parse().unwrap();
        for i in 0..count {case(i);}
        println!("siblings={count}");
    }
}
