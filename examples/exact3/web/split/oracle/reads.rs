// Differential for the additional text readers. The exact library
// header and the lexical word predicate come from the pinned private bodies.
include!(env!("BINDINGS"));
include!(env!("REFERENCE"));

include!("map_cases.rs");

fn main() {
    let mut state=0xa48c176du32;
    let mut next=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223); (state>>8) as usize};
    let atoms:&[&[u8]]=&[b"",b"$",b"_",b"(",b")",b"\r\n",b"{}",b"=>",b"\0",b" ",b"this",
        b"new.target",b"arguments",b"x",b"9",b"/*",b"*/",b".",b"\xff",b"\xe2\x80",
        "π".as_bytes(),"漢".as_bytes(),"٣".as_bytes(),"🤔".as_bytes()];
    let mut wrapped=Vec::new();
    let mut input=Vec::new();
    let mut rows=Vec::new();
    let mut dst=vec![0;2048];
    let mut classes=[[0usize;4];2];
    for i in 0..1_000_000 {
        input.clear();
        for _ in 0..next()%17 {input.extend_from_slice(atoms[next()%atoms.len()]);}
        if i%5==0 {input.push((i/5) as u8);}
        if i%7==2 {input.extend_from_slice(b" this ");}
        if i%11==1 {input.extend_from_slice(b"new.target");}
        if i%13==0 {input.extend_from_slice(b"arguments");}
        if i%17==2 {input.extend_from_slice(b"\n()=>({a:[null, -2]})");}
        if i%101==0 {input.resize(1024,b'q');}
        wrapped.clear();
        let head=if i%8==0 {next()%HEAD.len()} else {HEAD.len()};
        wrapped.extend_from_slice(&HEAD.as_bytes()[..head]);
        if i%12==3 {wrapped[1]=b'X';}
        wrapped.extend_from_slice(&input);
        if i%6!=1 {wrapped.push(b'}');}
        let expected=std::str::from_utf8(&wrapped).map_err(|_|-2)
            .and_then(|s|arm_source(s).map_err(|_|-3));
        let cap=match (&expected,i%3) {
            (Ok(s),0)=>s.len()-1,
            (Ok(s),1)=>s.len(),
            _=>dst.len()-1,
        };
        dst[cap]=0xa5;
        let actual=ffi::web_split_arm_source(&wrapped,&mut dst[..cap]).unwrap();
        let (class,status)=match expected {
            Err(code)=>(if code==-2 {2} else {3},code),
            Ok(s) if s.len()>cap=>(1,-1),
            Ok(s)=>{
                assert_eq!(&dst[..s.len()],s.as_bytes(),"arm {i}: {wrapped:?}");
                (0,s.len() as i64)
            }
        };
        assert_eq!(actual,status,"arm {i}: {wrapped:?}");
        assert_eq!(dst[cap],0xa5);
        classes[0][class]+=1;
        // A parser-provided arrow nested inside inert containers has the
        // same result as the original arrow, regardless of nesting depth.
        rows.clear();
        for _ in 0..next()%10 {rows.extend([7,1,0,0,0]);}
        rows.extend([3,0,0,0,input.len() as u32]);
        let value=ffi::web_split_inert(&input,&rows).unwrap();
        let (class,answer)=match std::str::from_utf8(&input) {
            Err(_)=>(2,-2),
            Ok(s) if arrow(s)=>(0,1),
            Ok(_)=>(1,0),
        };
        assert_eq!(value,answer,"arrow {i}: {input:?}");
        classes[1][class]+=1;
    }
    // Verify the base Unicode predicate through the actual word reader.
    // Every Rust scalar appears at both ends of the word. An identifier
    // neighbor prevents capture. A delimiter leaves a complete word.
    let mut scalars=[0usize;2];
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let ident=c.is_alphanumeric() || c=='$' || c=='_';
        for s in [format!("{c}this"),format!("this{c}")] {
            let node=[3,0,0,0,s.len() as u32];
            let got=ffi::web_split_inert(s.as_bytes(),&node).unwrap();
            assert_eq!(got,ident as i64,"prefix or suffix {s:?}");
        }
        scalars[ident as usize]+=1;
    }
    // Compare the original publisher's replacement bytes for selected
    // sites and the exact identity on ordinary sites. Include a module
    // that already has the replacement, partial needles and mixed inputs.
    let fresh=b"if(fresh||node.getAttribute(name)!==String(value))node.setAttribute(name,value);";
    let plain=b"if(node.getAttribute(name)!==String(value))node.setAttribute(name,value);";
    let done=rewrite_dynamic_styles_to_cssom(std::str::from_utf8(fresh).unwrap());
    let pieces:&[&[u8]]=&[b"",b"\n",b"\r\n",b"\0",b";",b"{}",b"\xff",b"\xe2\x80",
        b"if(",b"if(name==='style')",fresh,plain,&fresh[..fresh.len()-1],
        &plain[1..],b"(",b")",b"/*",b"*/","π".as_bytes()];
    let mut styles=[0usize;4];
    let mut out=vec![0;16384];
    for i in 0..1_000_000 {
        let tag=match i%4 {0=>"widget-surface",1=>"remote-surface",2=>"widget-surfacX",_=>""};
        input.clear();
        if i%23==0 { input.extend_from_slice(done.as_bytes()); }
        for _ in 0..next()%12 { input.extend_from_slice(pieces[next()%pieces.len()]); }
        if i%7==0 { input.push((i/7) as u8); }
        if i%17==0 { input.extend_from_slice(plain); }
        if i%29==0 { input.extend_from_slice(fresh); }
        let expected=std::str::from_utf8(&input).ok().map(|s|
            if i%4<2 {rewrite_dynamic_styles_to_cssom(s)} else {s.to_owned()});
        let cap=match (&expected,i%3) {
            (Some(s),0) if !s.is_empty()=>s.len()-1,
            (Some(s),1)=>s.len(),
            _=>out.len()-1,
        };
        out[cap]=0xa5;
        let actual=ffi::web_split_styles(tag.as_bytes(),&[0,tag.len() as u32],0,&input,&mut out[..cap]).unwrap();
        let (class,want)=match expected {
            None=>(3,-2),
            Some(s) if s.len()>cap=>(2,-1),
            Some(s)=>{
                assert_eq!(&out[..s.len()],s.as_bytes(),"style {i} {tag}: {input:?}");
                ((s.as_bytes()!=input) as usize,s.len() as i64)
            }
        };
        assert_eq!(actual,want,"style {i} {tag}: {input:?}");
        assert_eq!(out[cap],0xa5,"style {i} {tag}: {input:?}");
        styles[class]+=1;
    }
    // The scope has already selected an item. Render the pinned format
    // expression even when the selected item is the empty string.
    let mut tabs=[0usize;5];
    for i in 0..1_000_000 {
        input.clear();
        if i%8!=0 {
            for _ in 0..next()%12 { input.extend_from_slice(atoms[next()%atoms.len()]); }
            if i%5==0 {input.push((i/5) as u8);}
            if i%31==0 {input.extend_from_slice(b"items[42]");}
        }
        let panel=i%7!=0;
        let expected=std::str::from_utf8(&input).map(|s|
            if panel {tab_expr(s).unwrap()} else {String::new()});
        let cap=match &expected {
            Ok(s) if i%3==0 && !s.is_empty()=>s.len()-1,
            Ok(s)=>s.len(),
            _=>out.len()-1
        };
        out[cap]=0xa5;
        let got=ffi::web_split_tab(&input,panel as u8,&mut out[..cap]).unwrap();
        let (class,want)=match expected {
            Err(_)=>(3,-2),
            Ok(s) if s.len()>cap=>(2,-1),
            Ok(s)=>{
                assert_eq!(&out[..s.len()],s.as_bytes(),"tab {i}: {input:?}");
                (if !panel {4} else if input.is_empty() {0} else {1},s.len() as i64)
            }
        };
        assert_eq!(got,want,"tab {i}: {input:?}");
        assert_eq!(out[cap],0xa5,"tab {i}: {input:?}");
        tabs[class]+=1;
    }
    let maps=map_cases(&mut next);
    let reads=activation_cases(&mut next);
    let mut guard=[0usize;4];
    for i in 0..1_000_000 {
        let count=[0,1,2,3,u32::MAX][next()%5];
        let mut bytes=MODULE_HEAD.as_bytes().to_vec();
        match i%6 {
            0=>bytes.truncate(next()%bytes.len()),
            1=>{let j=next()%bytes.len();bytes[j]^=1},
            2=>bytes.push(255),
            3=>bytes.push((i/6) as u8),
            4=>for _ in 0..next()%16 {bytes.extend_from_slice(atoms[next()%atoms.len()])},
            _=>{}
        }
        let (class,want)=if count<2 {(0,0)} else {
            match std::str::from_utf8(&bytes) {
                Err(_)=>(1,-2),
                Ok(s) if !s.starts_with(MODULE_HEAD)=>(2,-3),
                _=>(3,1)
            }
        };
        let got=ffi::web_split_share_input(count,&bytes).unwrap();
        assert_eq!(got,want,"share input {i}: {count} {bytes:?}");
        guard[class]+=1;
    }
    println!("[{:?},{:?},{styles:?},{scalars:?},{tabs:?},{maps:?},{reads:?},{guard:?}]",classes[0],classes[1]);
}
