// The marked bodies are original Rust from the pin. Only the provider
// boundary is synthetic. No serde code enters the products adapter.
#![allow(dead_code,unused_imports)]
use std::collections::BTreeMap;
use std::ffi::{OsStr,OsString};
use std::os::unix::ffi::{OsStrExt,OsStringExt};
use std::path::{Path,PathBuf};
type Result<T> = std::result::Result<T,String>;
mod k { include!("abi/products.rs"); }
mod reference {
    use super::*;
    // PUBLICATION
    // CONTACTS
    fn root()->PathBuf { "/root".into() }
    // DIRECTORY
}
fn frame(dst:&mut Vec<u8>, s:&str) {
    dst.extend((s.len() as u32).to_le_bytes());
    dst.extend(s.as_bytes());
}
fn expected(bytes:&[u8])->Result<Vec<u8>> {
    let json=serde_json::from_slice(if bytes.is_empty(){b"{}"}else{bytes}).map_err(|e|e.to_string())?;
    let launch=reference::launch_link(&json)?;
    let worlds=reference::worlds(&json)?;
    let contacts=reference::contact_surfaces(&json,&worlds)?;
    let mut out=vec![];
    for name in contacts {frame(&mut out,&name);}
    let split=out.len() as u32;
    for (name,pkg) in worlds {frame(&mut out,&name);frame(&mut out,&pkg);}
    out.extend(split.to_le_bytes());
    out.push(launch as u8);
    Ok(out)
}
fn actual(bytes:&[u8])->Result<Vec<u8>> {
    let mut j=[0;23];
    j[0]=1;
    j[7]=5;
    let mut c=[0;8];
    for i in 0..3 {
        assert_eq!(k::at_products_inputs(&mut j,&c).unwrap(),1);
        assert_eq!(j[11],28+i);
        c[..4].copy_from_slice(&j[9..13]);
        c[6]=i;
    }
    let mut events=vec![0;4*bytes.len()+8];
    let mut text=vec![0;bytes.len()];
    let mut keys=vec![0;bytes.len()];
    let mut out=vec![0;bytes.len()+128];
    loop {
        let before=j;
        let n=k::at_products_manifest(&mut j,bytes,&mut events,&mut text,&mut keys,&mut out).unwrap();
        if n<0 {
            assert!(n > -4294967296 && (-n as usize)>out.len());
            assert_eq!(before,j);
            out.resize(-n as usize,0);
            continue
        }
        out.truncate(n as u32 as usize);
        if n>>32!=0 {
            while j[11]==33 {
                c[..4].copy_from_slice(&j[9..13]);
                k::at_products_inputs(&mut j,&c).unwrap();
            }
            assert_eq!((j[4],j[22],j[8]),(1,0,u32::MAX as u64));
            return Err(String::from_utf8(out).unwrap())
        }
        assert_eq!((j[2],j[6],j[7],j[8]),(6,5,0,1));
        return Ok(out)
    }
}
fn hex(s:&[u8])->String {s.iter().map(|b|format!("{b:02x}")).collect()}
fn fixed() {
    // CASES
}
fn random(seed:&mut u64)->usize {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*seed>>30) as usize
}
fn manifest(i:usize,r:usize)->Vec<u8> {
    let mut key=format!("s{:x}",r);
    if i%61==0 {key="\\u0000\\n\\\"".into();}
    let s=match i%20 {
        0=>format!("{{\"worlds\":{{\"z\":\"p\",\"{key}\":\"q\",\"a\":\"e\"}},\"apple\":{{\"twoFingerWorlds\":[\"z\",\"{key}\"]}}}}"),
        1=>format!("{{\"worlds\":{{\"{key}\":0,\"{key}\":\"ok\"}}}}"),
        2=>format!("{{\"worlds\":{{\"{key}\":\"\\u2002\"}}}}"),
        3=>format!("{{\"worlds\":{{\"{key}\":false,\"a\":null}}}}"),
        4=>format!("{{\"apple\":{{\"twoFingerWorlds\":[\"{key}\"]}}}}"),
        5=>format!("{{\"apple\":{{\"launchLink\":{},\"twoFingerWorlds\":[\"{key}\",\"{key}\"]}},\"worlds\":{{\"{key}\":\"p\"}}}}",r&1==0),
        6=>format!("{{\"apple\":{{\"launchLink\":{r}}}}}"),
        7=>format!("{{\"apple\":{{\"twoFingerWorlds\":{r}}}}}"),
        8=>format!("{{\"apple\":{{\"launchLink\":false}},\"worlds\":{{\"{key}\":\"🚀\"}}}}"),
        9=>format!("{{\"worlds\":{{\"\\t\":\"{key}\"}}}}"),
        10=>format!("{{\"apple\":{r},\"worlds\":42}}"),
        11=>format!("{{\"worlds\":[{r}]}}"),
        12=>format!("{{\"x\": [\n [{r}, {{\"y\":[]}}]], \"apple\":{{}}}}"),
        13=>format!("{{\"worlds\":{{\"{key}\":\"\\ud83c\\udf0b\"}}}}"),
        14=>format!("{{\"apple\":false,\"apple\":{{\"launchLink\":true}},\"x\":{r}}}"),
        15=>format!("{{\"worlds\":{{\"a\":\"{key}\"}},\"worlds\":{{}}}}"),
        16=>format!("{{\"apple\":{{\"twoFingerWorlds\":[{r}]}}}}"),
        17=>format!("{{\"worlds\":{{\"{key}\":\"\"}}}}"),
        18=>format!("{{\"apple\":{{\"launchLink\":true}},\"x\":\"{}\"}}","x".repeat(r%128)),
        _=>return vec![b'[', (i/20) as u8, b']'],
    };
    s.into_bytes()
}
fn main(){
    let count:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    if count==0 {fixed();return;}
    let mut seed=0x67a4f9u64;
    let mut failures=0;
    let mut checked=0;
    for i in 0..count {
        let r=random(&mut seed);
        let bytes=manifest(i,r);
        build_text(i,r);
        directory(i,r);
        let want=expected(&bytes);
        let got=std::panic::catch_unwind(||actual(&bytes)).unwrap_or_else(|_|panic!("trap at {i}: {bytes:?}"));
        assert_eq!(got,want,"manifest at {i}: {bytes:?}");
        if want.is_err() {failures+=1;}
        checked+=1;
    }
    println!("directory {checked} 0\nneed_root {checked} 0\nsource {checked} 0");
    println!("manifest {checked} {failures}");
    println!("identity {} 0\nfixtures {checked} 0\ndeclaration {checked} 0",2*checked);
}


fn build_text(i:usize,r:usize) {
    let choices=["","hello","α🚀","notes","apple-images","apple-list","apple-appearance","apple-list-loopback","phase-urls","phase-urls-x","apple-vectors-é","apple-tabs","apple-fields","apple-alerts","product-tabs","native-callbacks","a/\nb","/","x\0y","a\u{2003}"];
    let fresh;
    let app=if i%5==0 {fresh=format!("phase-urls-{r}");fresh.as_str()}else{choices[r%choices.len()]};
    let label=choices[(r>>9)%choices.len()];
    let suffix=choices[(r>>7)%choices.len()];
    let session=choices[(r>>4)%choices.len()];
    let bits=(r%32) as u32;
    let simulator=bits&1!=0;
    let development=bits&2!=0;
    let origin=(bits&4!=0).then_some(());
    let resident=(bits&8!=0).then_some((session,(),()));
    let probe=(bits&16!=0).then_some(origin_product::Probe{name:label});
    let own=Engine(suffix);
    // IDENTITY
    let mut dst=[0;512];
    for (id,want) in [(false,name),(true,identifier)] {
        let n=k::at_products_identity(id,simulator,development,origin.is_some(),resident.is_some(),probe.is_some(),app.as_bytes(),suffix.as_bytes(),session.as_bytes(),label.as_bytes(),&mut dst).unwrap();
        assert_eq!(n,want.len() as i64,"identity {i}: {app:?}");
        assert_eq!(&dst[..n as usize],want.as_bytes(),"identity {i}: {app:?}");
    }
    assert_eq!(k::at_products_fixtures(app.as_bytes(),simulator,development,resident.is_some()).unwrap(),fixtures(app,(bits&3)|((bits&8)>>1)),"fixture {i}: {app:?}");
    let selected_inputs=(bits&16!=0).then_some(());
    let text_styles=development;
    let worker_engine=simulator;
    let create=label;
    let mut header=String::new();
    // HEADER
    let n=k::at_products_declaration(resident.is_some(),selected_inputs.is_some(),origin.is_some(),worker_engine,text_styles,create.as_bytes(),&mut dst).unwrap();
    assert_eq!(n,header.len() as i64,"header {i}: {label:?}");
    assert_eq!(&dst[..n as usize],header.as_bytes(),"header {i}: {label:?}");
}

fn directory(i:usize,r:usize) {
    use std::env::{set_var,remove_var};
    let chosen=format!("app-{r:x}");
    let app=["","/absolute","λ","./a","//x","a b","a\tb","..","a/","hello",&chosen][r%11];
    let shared=format!("target/skelios/{app}");
    let names=match i%8 {
        0=>format!("\u{2003}{shared}\n").into_bytes(),
        1=>format!("other {shared}\tother").into_bytes(),
        2=>[shared.as_bytes(),b" \xff"].concat(),
        3=>format!("!{shared}").into_bytes(),
        4=>format!("{shared}x").into_bytes(),
        5=>vec![1+((i/8)%255) as u8],
        6=>format!("\n{shared}\u{a0}").into_bytes(),
        _=>vec![],
    };
    let private:&[u8]=[b"/private/".as_slice(),b"",b"\xffp",b"/x",b"/"][(r>>9)%5];
    let present=r&8!=0;
    set_var("EXACT_HOURLY_SHARED_PRODUCTS", OsStr::from_bytes(&names));
    if present {set_var("EXACT_HOURLY_PRODUCTS", OsStr::from_bytes(private));}
    else {remove_var("EXACT_HOURLY_PRODUCTS");}
    let wanted=reference::product_directory(app);
    let bytes=wanted.as_os_str().as_bytes();
    let mut dst=[0;256];
    let root=k::at_products_need_root(&names,app.as_bytes(),present).unwrap();
    assert_eq!(root,bytes.starts_with(b"/root/target/skelios/"),"lookup {i}: {app:?} {names:?}");
    let n=k::at_product_directory(b"/root",app.as_bytes(),&names,private,present,&mut dst).unwrap();
    assert_eq!(n,bytes.len() as i64,"length {i}: {app:?} {names:?}");
    assert_eq!(&dst[..n as usize],bytes,"path {i}: {app:?} {names:?}");
    let source=reference::source(app);
    let n=k::at_products_source(k::at_build_app().unwrap(),b"/root",app.as_bytes(),&mut dst).unwrap();
    assert_eq!(&dst[..n as usize],source.as_os_str().as_bytes(),"source {i}: {app:?}");
}
