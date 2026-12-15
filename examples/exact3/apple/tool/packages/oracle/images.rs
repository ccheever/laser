use std::path::Path;
fn field(dst:&mut Vec<u8>,v:&str){dst.extend(u32::try_from(v.len()).unwrap().to_le_bytes());dst.extend(v.as_bytes());}
fn strings(args:&[&str])->Vec<String>{args.iter().map(|s|s.to_string()).collect()}
fn fields(v:&[String])->Vec<u8>{let mut b=vec![];for item in v{field(&mut b,item);}b}
fn emit(name:&str,m:u8,input:&[u8],answer:&[u8]){
    let hex=|b:&[u8]|b.iter().map(|v|format!("{v:02x}")).collect::<String>();
    println!("{name}\t{m:02x}{}\t{}",hex(input),hex(answer));
}

fn platform(triple:&str)->Result<Vec<u8>,String>{
    TARGET_BODY
    let mut data=vec![0];
    for v in [arch,platform,minimum]{field(&mut data,v);}
    Ok(data)
}
fn rpath(triple:&str)->Result<Vec<u8>,String>{
    let resources=Path::new("App/Contents/Resources");
    RPATH_BODY
    let mut args=Vec::<String>::new();
    RPATH_ARGS
    Ok(fields(&args))
}

struct Framework {id:String,path:&'static Path,dependencies:Vec<String>}
fn stage(dynamic:&[Framework],framework:&Framework)->Result<(),String>{
    REQUIRE_BODY
    Ok(())
}
fn main(){
    for triple in ["arm64-apple-macos14","arm64-apple-ios17.1-simulator","x86_64-apple-ios","apple","a-apple-watchos10","-apple-ios-simulator","arm64-apple-ios15","x-apple-macos-apple-ios"]{
        emit("image",0,triple.as_bytes(),&platform(triple).unwrap_or_else(String::into_bytes));
        emit("image",3,triple.as_bytes(),&rpath(triple).unwrap());
    }
    for name in ["MapKit","Viewer_3"]{
        for current in [None,Some("A".to_string()),Some("X1".to_string())]{
            ID_BODY
            let mut input=Vec::new();
            field(&mut input,name);
            if let Some(v)=current{field(&mut input,&v);}
            emit("image",1,&input,id.as_bytes());
        }
    }
    for text in ["","image\nself","title\r\nid\r\n\t@rpath/A (compatibility version 2.0)\r\n /usr/lib/libc.dylib\n /System/Library/Frameworks/Kit\n\n","a\nb\n\u{2009}a path\u{2009}\n/usr/lib2/foo\n /System/Other (compatibility\n@rpath/é"]{
        let dependencies:Vec<String>=text DEPS_BODY
        emit("image",2,text.as_bytes(),&fields(&dependencies));
    }
    for keys in [vec![],vec!["A","B"],vec!["B","A","C"]]{
        let dynamic:Vec<_>=keys.iter().map(|k|Framework{id:k.to_string(),path:Path::new("root"),dependencies:vec![]}).collect();
        for needs in [vec![],vec!["A"],vec!["B","C","Z"],vec!["C","B"],vec!["A","A","B"]]{
            let framework=Framework{id:String::new(),path:Path::new("p"),dependencies:strings(&needs)};
            let ids=fields(&strings(&keys));
            let mut data=(ids.len() as u32).to_le_bytes().to_vec();
            data.extend(ids);
            data.extend(fields(&framework.dependencies));
            let missing=match stage(&dynamic,&framework) {
                Ok(_)=>0,
                Err(err)=>1+needs.iter().position(|k|err.contains(&format!("requires {k}."))).unwrap(),
            };
            emit("embed",0,&data,&[missing as u8]);
        }
    }
}
