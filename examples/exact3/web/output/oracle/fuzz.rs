#[path="output.rs"] mod k;
#[path="local_delivery.rs"] mod local_delivery;
use std::collections::BTreeMap;
include!("attach.rs");
fn next(seed:&mut u64,n:usize)->usize{
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed>>32) as usize%n
}
fn main(){
    let parts=["","let carry;","// carry\n","/*send*/","'send'","'\\\'carry'","obj?.","a++"," a--","a/b"," /= ",
        "function f(send){send()}","{","}","[","]","(",")","carry","encode","requestFor","routeGates",
        "return /[a-b/]/gi;","a / send","\u{200c}","猫","λ","\u{2003}","\0","\u{1}","\n",
        "var {k:encode}=v;","\u{60}a${carry}\u{60}","...","{carry:1}","for(let carry of a){carry}","{let send}send",
        "const [send]=o","typeof /send/","reconcile","land","$","_","?","//","/","/*","*/"];
    let mut seed=0x5eed_u64;
    let mut dst=[0;512];
    for i in 0..1_000_000 {
        let mut s=String::new();
        for _ in 0..next(&mut seed,9) {s.push_str(parts[next(&mut seed,parts.len())]);}
        let why=local_delivery::check(&s).err().unwrap_or_default();
        let n=k::web_local_delivery_check(s.as_bytes(),&mut dst).unwrap();
        assert_eq!(n,why.len() as i64,"{i} {s:?}");
        assert_eq!(&dst[..n as usize],why.as_bytes(),"{i} {s:?}");
        let path="a/".repeat(next(&mut seed,10))+[".html","index.html","p.htm","p.HTML","名.html"][next(&mut seed,5)];
        if next(&mut seed,2)==0{s.push_str("</body>");}
        if next(&mut seed,2)==0{s.push_str("⚑</body>tail");}
        let mut doc=s.into_bytes();
        if i%4==0 {doc.insert(0,(i/4) as u8);}
        let mut files=BTreeMap::from([(path.clone(),doc.clone())]);
        attach_prepared(vec![],&mut files);
        let n=k::web_delivery_attach_prepared(path.as_bytes(),&doc,&mut dst).unwrap();
        assert_eq!(n,files[&path].len() as i64,"{i} {path} {doc:?}");
        assert_eq!(&dst[..n as usize],files[&path],"{i} {path} {doc:?}");
    }
    let mut key=[0;13];
    let mut bytes=vec![0;DELIVERY_JS.len()];
    let n=k::web_output_delivery_file(1,b"{}",&mut key,&mut bytes).unwrap();
    assert_eq!(n,bytes.len() as i64);
    assert_eq!(bytes,DELIVERY_JS.as_bytes());
    assert_eq!(&key[..11],b"delivery.js");
    let names=["","a","aa","aac","aa/b","z","é","Σ","\0","λ","a/","ß","SS"];
    for _ in 0..100_000 {
        let count=next(&mut seed,25);
        let files=next(&mut seed,count+1);
        let mut data=String::new();
        let mut ends=Vec::new();
        let mut expected=BTreeMap::new();
        for i in 0..count {
            let name=names[next(&mut seed,names.len())];
            data.push_str(name);
            ends.push(data.len() as u32);
            let v=expected.entry(name).or_insert([0u32;2]);
            if i<files {v[0]=(i+1) as u32} else {v[1]=(i+1-files) as u32}
        }
        let mut rows=[0;48];
        let mut flags=[0;24];
        let n=k::web_output_inventory(data.as_bytes(),&ends,files as u32,&mut rows,&mut flags).unwrap();
        assert_eq!(n,expected.len() as i64);
        for (i,pair) in expected.values().enumerate() {
            assert_eq!(&rows[2*i..2*i+2],pair);
            assert_eq!(flags[i],(pair[0]!=0) as u8+2*(pair[1]!=0) as u8);
        }
    }
    println!("1000000 1000000 {} 100000",bytes.len());
}
