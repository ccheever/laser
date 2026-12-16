// Only the host operations change. Preserve the Rust dependency and
// staging statements, including the exact order of prior effects.
use std::{cell::RefCell,path::{Path,PathBuf}};
use super::{field,path};
thread_local!{static LOG:RefCell<Vec<u8>>=Default::default();}
fn operation(op:u8,a:&Path,b:&Path){
    LOG.with(|l|{
        let mut v=l.borrow_mut();v.push(op);path(&mut v,a);path(&mut v,b);
    })
}
fn copy_dir(src:&Path,dst:&Path,_:bool)->Result<(),String>{operation(1,src,dst);Ok(())}
fn symlink(a:impl AsRef<Path>,b:impl AsRef<Path>)->std::io::Result<()>{operation(2,a.as_ref(),b.as_ref());Ok(())}
fn probe_dir(dir:&Path)->bool{
    LOG.with(|l|{let mut v=l.borrow_mut();v.push(3);path(&mut v,dir);});
    false
}
fn tool(v:&[&str])->Result<(),String>{
    LOG.with(|l|{let mut bytes=l.borrow_mut();bytes.push(4);for s in v{field(&mut bytes,s);}});
    Ok(())
}
IMAGE_ROW
impl Framework<'_>{
    IMAGE_STAGE
}
fn run(root:&Path,dynamic:&[Framework])->Result<(),String>{
    IMAGE_CHECK
    Ok(())
}
pub fn case(k:usize)->(u8,Vec<u8>,Vec<u8>){
    let root=PathBuf::from(format!("Bundle{}/Frameworks",k%99991));
    let mut input=vec![];
    path(&mut input,&root);
    let paths=[Path::new("A/Map.framework"),Path::new("B/Extra.framework"),Path::new("C/C_3.framework")];
    let mut rows=Vec::new();
    for (i,path) in paths.iter().enumerate().take(k%4){
        let name=path.file_stem().unwrap().to_str().unwrap();
        let current=((k+i)&2!=0).then(||format!("A{}",k%11));
        let arch=if k&1==0{"arm64"}else{"x86_64"};
        let fat=(k+i)&4!=0;
        let id=format!("@rpath/{name}");
        let mut dependencies=vec![];
        if k&8!=0{dependencies.push("@rpath/Map".to_owned());}
        if k%5==i{dependencies.push(format!("missing-{k}"));}
        if k%7==i{dependencies.push("@rpath/Extra".into());}
        for item in [path.to_str().unwrap(),name,current.as_deref().unwrap_or(""),arch]{field(&mut input,item);}
        input.push(fat.into());
        field(&mut input,&id);
        let mut v=vec![];
        for x in &dependencies{field(&mut v,x);}
        field(&mut input,v);
        rows.push(Framework{path,name,version:current,arch,fat,id,dependencies});
    }
    let result=run(&root,&rows);
    let mut data=LOG.with(|l|std::mem::take(&mut *l.borrow_mut()));
    if let Err(err)=result{data.push(0);data.extend(err.as_bytes());}
    (0,input,data)
}
