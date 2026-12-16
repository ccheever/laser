#[path="output.rs"] mod k;
#[path="local_delivery.rs"] mod local_delivery;
use std::collections::{BTreeMap,BTreeSet};
include!("map_cases.rs");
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
    let mut result=vec![0;65536];
    let mut attachments=0;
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
        for (bit,name) in ["delivery.js","delivery.json","delivery.jsk","x","a","delivery.jsonz"].iter().enumerate(){
            if i&(1<<bit)!=0 {files.insert(name.to_string(),vec![0xff]);}
        }
        let sources:Vec<_>=files.keys().cloned().collect();
        let mut names=String::new();
        let ends:Vec<_>=sources.iter().map(|key|{names.push_str(key);names.len() as u32}).collect();
        let canonical=format!("{{\"case\":{i}}}").into_bytes();
        let n=k::web_output_delivery_map(&file_map::flat(&files),&canonical,&mut result).unwrap();
        attach_prepared(canonical,&mut files);
        assert_eq!(&result[..usize::try_from(n).unwrap()],file_map::flat(&files),"signed {i} {sources:?}");
        let mut order=[0;9];
        let got=k::web_output_delivery_order(names.as_bytes(),&ends,&mut order).unwrap();
        assert_eq!(got,files.len() as i64,"{i} {sources:?}");
        for (&tag,key) in order.iter().zip(files.keys()) {
            let actual=match tag {0=>"delivery.json",1=>"delivery.js",_=>sources[tag as usize-2].as_str()};
            assert_eq!(actual,key,"{i} {sources:?}");
            assert_eq!(tag<2,key=="delivery.json"||key=="delivery.js");
        }
        let mut key=[0;96];
        let mut len=[0];
        let entry=k::web_output_delivery_entry(2,path.as_bytes(),&doc,b"",&mut len,&mut key,&mut dst).unwrap();
        assert_eq!(&key[..len[0] as usize],path.as_bytes());
        assert_eq!(entry,files[&path].len() as i64);
        assert_eq!(&dst[..entry as usize],files[&path]);
        let n=k::web_delivery_attach_prepared(path.as_bytes(),&doc,&mut dst).unwrap();
        assert_eq!(n,files[&path].len() as i64,"{i} {path} {doc:?}");
        assert_eq!(&dst[..n as usize],files[&path],"{i} {path} {doc:?}");
        attachments+=1;
    }
    let mut key=[0;13];
    let mut bytes=vec![0;DELIVERY_JS.len()];
    let n=k::web_output_delivery_file(1,b"{}",&mut key,&mut bytes).unwrap();
    assert_eq!(n,bytes.len() as i64);
    assert_eq!(bytes,DELIVERY_JS.as_bytes());
    assert_eq!(&key[..11],b"delivery.js");
    let names=["","a","aa","aac","aa/b","z","é","Σ","\0","λ","a/","ß","SS"];
    let mut inventories=0;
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
        inventories+=1;
    }
    // A host supplies counts in dispatch order. The original publisher
    // indexes them by revision, including non-adjacent duplicates.
    let mut trials=0;
    for case in 0..1_000_000 {
        let n=next(&mut seed,13);
        let policy=(case%17==0) as u32;
        let mut keys=[0u8;12];
        let mut ends=[0u32;12];
        let mut raw=[0u64;12];
        let mut map=BTreeMap::new();
        for i in 0..n {
            keys[i]=b'a'+next(&mut seed,7) as u8;
            ends[i]=i as u32+1;
            raw[i]=next(&mut seed,101) as u64;
            if policy==0 {map.entry(keys[i]).or_insert(i);}
        }
        let mut jobs=[0;12];
        let mut totals=[0;2];
        let m=k::web_measure_brotli_parallel(&keys[..n],&ends[..n],&raw[..n],policy,
            next(&mut seed,14) as u32,&mut jobs,&mut totals).unwrap();
        let mut expected:Vec<_>=map.values().copied().collect();
        expected.sort_by_key(|&i|(std::cmp::Reverse(raw[i]),keys[i]));
        assert_eq!(m,expected.len() as i64,"{case}");
        assert_eq!(totals[0],expected.iter().map(|&i|raw[i]).sum::<u64>());
        let mut lengths=[0;12];
        for (j,&i) in expected.iter().enumerate(){
            assert_eq!(jobs[j],i as u32,"{case} {keys:?}");
            lengths[j]=i as u64+11;
        }
        let mut answer=[0;12];
        assert_eq!(k::web_output_collect(&keys[..n],&ends[..n],&jobs[..m as usize],
            &lengths[..m as usize],policy,&mut answer).unwrap(),n as i64);
        for i in 0..n {assert_eq!(answer[i],map.get(&keys[i]).map_or(0,|&j|j as u64+11),"{case} {keys:?}");}
        trials+=1;
    }
    let published=publication_maps(&mut seed);
    let sidecars=sidecar_maps(&mut seed);
    println!("{attachments} {attachments} {} {inventories} {trials} {attachments} {published} {sidecars}",bytes.len());
}
