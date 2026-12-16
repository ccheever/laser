// Feed the same path loans and source ID to the pinned JSON writer and K.
fn provenance_cases(i:usize,r:u64,mut span:Span) {
    let root=Path::new(["/app","/","",".","./app","app","/apple","/app/."][r as usize%8]);
    let mut paths:Vec<std::path::PathBuf>=["/app","/app//./dir///part.contract/","/apple/card",
        "/app/../pkg/./entry","/elsewhere/./entry/","relative","/app/🌐","/app/","","./a","././",".//./a/.","app/x","./app/x","/app/x//","/apple/x","a/./"]
        .into_iter().map(Into::into).collect();
    #[cfg(unix)] {
        use std::os::unix::ffi::OsStringExt;
        let mut bytes=b"/app/path/".to_vec();
        bytes.extend_from_slice(&r.to_le_bytes());
        bytes.extend_from_slice(b"/\xf0\x90");
        paths.push(std::ffi::OsString::from_vec(bytes).into());
    }
    let sources=pinned::Paths{paths};
    let context=ProvenanceCtx{sources:&sources,app_root:root};
    let mut bytes=Vec::new();
    let ends:Vec<_>=sources.paths().iter().map(|p|{
        bytes.extend_from_slice(p.as_os_str().as_encoded_bytes());
        bytes.len() as u32
    }).collect();
    let mut dst=vec![0;bytes.len()*3];
    span.line=r as u32;
    span.col=(r>>32) as u32;
    span.end_col=i as u32;
    for id in [i%ends.len(),ends.len()-1,ends.len(),u32::MAX as usize] {
        span.source_id=id as u32;
        let present=i%13!=12;
        let mut expected=serde_json::json!({});
        attach_span(&mut expected,span,present.then_some(&context));
        let mut loc=[0;5];
        assert!(k::cli_span_label(present,span.source_id,span.line,span.col,span.end_col,
            root.as_os_str().as_encoded_bytes(),&bytes,&ends,&mut loc,&mut dst).unwrap());
        assert_eq!(loc[0],if expected.get("file").is_some(){span.source_id}else{u32::MAX});
        let mut got=serde_json::json!({"line":loc[1],"col":loc[2],"end_col":loc[3]});
        if loc[0]!=u32::MAX {
            got["file"]=std::str::from_utf8(&dst[..loc[4] as usize]).unwrap().into();
        } else {assert_eq!(loc[4],0);}
        assert_eq!(got,expected,"source {id} iteration {i}");
    }

    // Repeat declarations within a component and across component boundaries.
    let mut file=contract_syntax::parse("component Root:\n  provide:\n    x = 1\n  inject:\n    y: number\n  view:\n    text(x)\n").unwrap();
    let template=file.components.pop().unwrap();
    let keys=["x","ā","z","xx","","é","e\u{301}","\0","\u{10ffff}"];
    let mut seed=r;
    for owner in 0..(r%9) {
        let mut c=template.clone();
        c.name=format!("C{}",owner%4);
        c.provides.clear();
        c.injects.clear();
        for j in 0..(seed%8) {
            seed=seed.rotate_left(7);
            let name=keys[(seed as usize)%keys.len()].to_owned();
            if j%2==0 {
                let mut item=template.provides[0].clone();
                item.name=name;
                c.provides.push(item);
            } else {
                let mut item=template.injects[0].clone();
                item.name=name;
                c.injects.push(item);
            }
        }
        seed=seed.rotate_right(3);
        file.components.push(c);
    }
    let (providers,injectors)=source_links(&file);
    for mode in 0..3 {
        let table=if mode==0 {&providers}else{&injectors};
        let mut list=Vec::new();
        let mut limits=Vec::new();
        for c in &file.components {
            if mode==0 {list.extend(c.provides.iter().map(|p|p.name.as_str()));}
            else {list.extend(c.injects.iter().map(|p|p.name.as_str()));}
            limits.push(list.len() as u32);
        }
        let mut text=Vec::new();
        let ends:Vec<_>=list.iter().map(|s|{
            text.extend_from_slice(s.as_bytes());
            text.len() as u32
        }).collect();
        let mut order=vec![0;list.len()];
        assert!(k::cli_link_index(&text,&ends,&mut order).unwrap());
        let range=|s:&str|k::cli_link_query(&text,&ends,&order,s.as_bytes()).unwrap();
        let names:Vec<_>=list.iter().map(|s|(range(s)>>32) as u32).collect();
        let mut answer=vec![0;names.len()];
        assert!(k::cli_component_links(mode,&names,&limits,&mut answer).unwrap());
        for key in keys.into_iter().chain(["absent"]) {
            let span=range(key);
            let got:Vec<_>=answer[(span>>32) as usize..span as u32 as usize].iter()
                .map(|&id|file.components[id as usize].name.clone()).collect();
            assert_eq!(got,table.get(key).cloned().unwrap_or_default(),"mode {mode} key {key:?}");
        }
    }
}

// Exercise exactly the adapter used by the Cargo suites, including the
// projection, index construction and all lookups. Count builds independently
// of timings so that a loaded host cannot disguise a per-lookup rebuild.
static LINK_BUILDS:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
mod measured {
    use crate::{Component,k as cli_k};
    include!("links.rs");
    pub fn queries(components:&[Component])->(Vec<Vec<&str>>,Vec<Vec<&str>>) {
        let providers=WhyLinks::new(components,true);
        let injectors=WhyLinks::new(components,false);
        (components.iter().map(|c|providers.get(&c.injects[0].name)).collect(),
         components.iter().map(|c|injectors.get(&c.provides[0].name)).collect())
    }
}
fn link_growth() {
    use std::{time::Instant,sync::atomic::Ordering};
    let mut file=contract_syntax::parse("component Root:\n  provide:\n    x = 1\n  inject:\n    y: number\n  view:\n    text(x)\n").unwrap();
    let template=file.components.pop().unwrap();
    for n in [1000usize,4000,16000] {
        for i in file.components.len()..n {
            let mut c=template.clone();
            c.name=format!("C{i}");
            c.provides[0].name=format!("k{}",i%97);
            c.injects[0].name=format!("k{}",(i+1)%97);
            file.components.push(c);
        }
        let start=Instant::now();
        let (p,j)=source_links(&file);
        let expect:Vec<_>=file.components.iter().map(|c|(
            p[&c.injects[0].name].iter().map(String::as_str).collect::<Vec<_>>(),
            j[&c.provides[0].name].iter().map(String::as_str).collect::<Vec<_>>()
        )).collect();
        let rust_ns=start.elapsed().as_nanos();
        LINK_BUILDS.store(0,Ordering::Relaxed);
        let start=Instant::now();
        let (providers,injectors)=measured::queries(&file.components);
        let k_ns=start.elapsed().as_nanos();
        let builds=LINK_BUILDS.load(Ordering::Relaxed);
        assert_eq!(builds,2,"{n} components");
        let mut answers=0usize;
        assert_eq!((providers.len(),injectors.len()),(n,n));
        for (i,(a,b)) in expect.iter().enumerate() {
            assert_eq!(providers[i].as_slice(),a.as_slice(),"provider {i} of {n}");
            assert_eq!(injectors[i].as_slice(),b.as_slice(),"injector {i} of {n}");
            answers+=a.len()+b.len();
        }
        println!("{n} {builds} {answers} {rust_ns} {k_ns}");
    }
}

// Both supported hosts lend POSIX OsStr bytes. Exercise prefix and
// non-prefix roots independently, including leading and interior dots.
fn label_case(i:usize,r:u64) {
    use std::os::unix::ffi::OsStrExt;
    let parts:&[&[u8]]=&[b"",b".",b"..",b"app",b"apple",b"a",b"/",b"///",b"\0",
        b"\xff",b"\xe0\x80",b"\xf0\x9f\x98",b"\xed\xa0\x80",b"\xf4\x90\x80\x80","🌐".as_bytes(),b"x."];
    let mut raw=Vec::new();
    if r&1!=0 {raw.push(b'/');}
    let mut split=raw.len();
    let count=(r>>1) as usize%9;
    for j in 0..count {
        if j>0 {raw.push(b'/');}
        raw.extend_from_slice(parts[((r>>(8+4*j))&15) as usize]);
        if j==(r>>44) as usize%count {split=raw.len();}
    }
    let root=match i%7 {0=>b"".as_slice(),1=>b".",2=>b"./app",3=>b"/app",_=>&raw[..split]};
    let path=Path::new(std::ffi::OsStr::from_bytes(&raw));
    let expected=path.strip_prefix(std::ffi::OsStr::from_bytes(root)).unwrap_or(path).to_string_lossy();
    let mut dst=[0;160];
    let mut loc=[0;5];
    assert!(k::cli_span_label(true,0,1,2,3,root,&raw,&[raw.len() as u32],&mut loc,&mut dst).unwrap(),
        "label {i} root {root:?} path {raw:?}");
    assert_eq!(loc,[0,1,2,3,expected.len() as u32],"label {i} root {root:?} path {raw:?}");
    assert_eq!(&dst[..loc[4] as usize],expected.as_bytes(),"label {i} root {root:?} path {raw:?}");
}
