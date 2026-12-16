// Execute the two implementations against identical component responses.
// Compare the complete tree after every run, including partial writes.
use std::{fs,path::{Path,PathBuf},cell::{Cell,RefCell}};
type Result<T> = std::result::Result<T,String>;
#[path="original.rs"] mod original;
#[path="linked.rs"] mod linked;
thread_local! {
    static MODE: Cell<u32> = Cell::new(0);
    static LOG: RefCell<Vec<String>> = RefCell::new(vec![]);
}
fn mode()->u32 {MODE.with(|m|m.get())}
fn log(s:&str){LOG.with(|v|v.borrow_mut().push(s.into()))}
fn strings(v:&[&str])->Vec<String>{v.iter().map(|s|s.to_string()).collect()}
fn run(prog:&str,args:&[String])->Result<String>{
    log(&format!("{prog} {args:?}"));
    if prog=="xcodebuild" {
        if mode()==7 {return Err("version unavailable".into())}
        return Ok("Xcode 26.2\nBuild version 17C52\n".into())
    }
    if mode()==6 {return Err("no SDK".into())}
    Ok(if args[2]=="--show-sdk-version" {" 26.2\n"} else {" 23C5\n"}.into())
}
enum ResidentKind {Core}
mod prebuilt {
    use super::*;
    pub mod k { include!("abi/prebuilt.rs"); }
    pub struct Prepared {pub host: PathBuf}
    pub fn prepare_for(_:ResidentKind,_:impl FnMut(&str)->Result<()>)->Result<Prepared>{
        log("prepare");
        if mode()==1 {return Err("prepare failed".into())}
        Ok(Prepared{host:"source".into()})
    }
}
mod core_product {
    use super::*;
    pub struct Product {pub bundle:PathBuf}
    pub fn build_dev_device()->Result<Product>{
        log("device");
        if mode()==1 {return Err("device failed".into())}
        Ok(Product{bundle:if mode()==10 {PathBuf::new()}else{"source/Hello.app".into()}})
    }
}
mod resident {
    use super::*;
    pub fn copy(src:&Path,dst:&Path)->Result<()>{
        log(&format!("copy {src:?} {dst:?}"));
        if mode()==3 {return Err("copy failed".into())}
        fs::create_dir_all(dst).unwrap();
        if mode()!=4 {fs::write(dst.join("Hello"),b"Hello").unwrap()}
        if mode()!=9 {
            fs::create_dir(dst.join("_CodeSignature")).unwrap();
            for item in ["hello.plan","hello.sites","hello.selections","vectors.bin","keep"] {
                fs::write(dst.join(item),item).unwrap();
            }
        }
        Ok(())
    }
}
mod ledger {include!("link.rs");}
fn tree(p:&Path,rows:&mut Vec<(PathBuf,Vec<u8>)>){
    if p.is_dir(){
        rows.push((p.into(),vec![]));
        for item in fs::read_dir(p).unwrap(){tree(&item.unwrap().path(),rows)}
    }else{rows.push((p.into(),fs::read(p).unwrap()))}
}
fn main(){
    let mut cases=0;
    for sim in [true,false] {
        for i in 0..=11 {
            MODE.with(|m|m.set(i));
            let run=|f:fn(&Path,&str)->Result<PathBuf>|{
                let out=Path::new("out");
                if out.exists(){fs::remove_dir_all(out).unwrap()}
                fs::create_dir_all("source").unwrap();
                let map=if i==5 {"# Symbols:\n0\t2\t[9] missing\n"} else {"# Object files:\n[3] mod.o\n# Symbols:\n0\t2\t[3] symbol\n"};
                fs::write("source/link.map",map).unwrap();
                if i==8 {fs::remove_file("source/link.map").unwrap()}
                if i==11 {fs::create_dir_all("out/apple/manifest.json").unwrap()}
                if i!=9 {
                    let dir=out.join(if sim{"apple/dev-sim/Hello.app"}else{"apple/dev-device/Hello.app"});
                    fs::create_dir_all(&dir).unwrap();
                    fs::write(dir.join("old"),b"old").unwrap();
                }
                let result=f(out,if i==2 {"bad"}else{"0123456789ABCDEFabcdef0123456789abcdef00"});
                let log=LOG.with(|v|v.take());
                let mut rows=vec![];
                if out.exists(){tree(out,&mut rows)}
                rows.sort();
                (result,log,rows)
            };
            let stock=run(if sim{original::pack_dev_sim}else{original::pack_dev_device});
            let k=run(if sim{linked::pack_dev_sim}else{linked::pack_dev_device});
            assert_eq!(stock.0.is_ok(),i==0 || i==9 || (sim && i==10));
            assert_eq!(stock,k,"sim={sim} mode={i}");
            cases+=1;
        }
    }
    println!("{cases}");
}
