mod k { include!(env!("ABI")); }
fn main(){
    let mut buf=vec![0u8;32768];
    let mut tags=[0];
    let mut seed=1879u32;
    let parts=["","[","]","\r\n","{x:[1]}","<","\\3c ","\u{0}",";","\t","\u{1b}","λ","☕️","🪟","é","\""];
    let fields=["devicePixelRatio","prefersColorScheme","prefersReducedMotion","devicePosture","horizontalViewportSegments","verticalViewportSegments"];
    let mut refused=0;
    let mut cases=0;
    for i in 0..1_000_000u32{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut bytes=fields[(seed%6) as usize].as_bytes().to_vec();
        if i==0 {
            bytes=b"devicePosture".repeat(5000);
        } else if i%5==0 {
            bytes.push((seed>>24) as u8);
            if i%19==0 {bytes.extend_from_slice(fields[(i%6) as usize].as_bytes());}
        } else if seed&7!=0 {
            let j=(seed>>8) as usize%bytes.len();
            bytes[j]=i as u8;
            if seed&16!=0{bytes.truncate(j+1)}
        }
        let expected=std::str::from_utf8(&bytes).map_or(-2,|s|topology::Field::named(s).map_or(-1,|v|v as i32));
        assert_eq!(k::web_viewport_field(&bytes).unwrap(),expected,"{i} {bytes:?}");
        let mut text=String::new();
        for j in 0..(seed%9) {text.push_str(parts[((seed>>(j*4))&15) as usize]);}
        if i%65536==0 {text.push_str(&"[".repeat(1024));text.push_str(&"]".repeat(1024));}
        let flags=(seed>>8)&7;
        let mut check=|op,f,id,s:&str,x:&str,answer:Result<String,String>|{
            let n=k::web_viewport_emit(op,f,id,s.as_bytes(),x.as_bytes(),&[],&mut tags,&mut buf).unwrap();
            let tag=if answer.is_ok(){0}else{5};
            let expected=answer.unwrap_or_else(|e|e);
            assert!(n==expected.len() as i64 && tags[0]==tag && buf[..n as usize]==*expected.as_bytes(),
                "case {i} seed {seed} op {op} flags {f} id {id} source {s:?} extra {x:?} result {n} tag {} expected {tag} {expected:?}",tags[0]);
            refused+=u64::from(tag==5);
        };
        let source=format!("{}{text}",["","..","...","...."][(seed&3) as usize]);
        check(1,flags,seed,&source,"",compute(&source,flags&1!=0,flags&2!=0,seed));
        let call=if flags&4==0{inline(seed,&text,&source)}else{flat(seed,&text,&source)};
        check(2,flags,seed,&source,&text,Ok(call));
        let mut sheet=Sheet::default();
        let alternate=parts[(seed>>28) as usize];
        sheet.style_rules(seed,[text.clone(),alternate.into(),source.clone()]);
        check(21,alternate.len() as u32,seed,&text,&format!("{alternate}{source}"),Ok(sheet.css));
        let id=seed%6;
        check(9,0,id,&text,"",Ok(topology::Field::named(fields[id as usize]).unwrap().valid(&text)));
        let hooks=(seed>>16)%128;
        let mut dom_source=String::new();
        for j in 0..hooks.min(5) {dom_source.push_str(DOM_HOOKS[j as usize].0);}
        if hooks>5 && hooks<125 {dom_source.push_str(DOM_HOOKS[(seed%5) as usize].0);}
        for _ in 0..(seed&3) {dom_source.push_str("cursor=cursor.nextElementSibling;")}
        dom_source.push_str(&text);
        check(3,15,0,&dom_source,&text,dom(dom_source.clone(),&text));
        cases+=1;
    }
    // The status and exact output remain observable at publication sizes.
    let input="A".repeat(16*1024*1024);
    let expected=topology::Field::named(fields[0]).unwrap().valid(&input);
    buf.resize(expected.len()+1,0);
    buf[expected.len()]=0xa5;
    for cap in [expected.len()-1,expected.len()] {
        let n=k::web_viewport_emit(9,0,0,input.as_bytes(),&[],&[],&mut tags,&mut buf[..cap]).unwrap();
        assert_eq!(buf[expected.len()],0xa5);
        if cap<expected.len(){assert_eq!(n,-1);}
        else {
            assert_eq!((n,tags[0]),(expected.len() as i64,0));
            assert!(buf[..cap]==*expected.as_bytes());
        }
    }
    println!("{cases} {refused}");
}
