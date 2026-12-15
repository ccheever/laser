include!("abi/regions.rs");
use std::collections::BTreeMap;
type Files=BTreeMap<String,Vec<u8>>;

fn main() {
    let markers=["/*region.data*/","/*region.source*/","/*region.kernel*/","/*region.redirects*/","/*region.hints*/"];
    let atoms=["","/","☃","a","regions/","-","_",".js","<","-->", "π", "\n", "\0","a/b","..","//","*/","/*","*region.data*/","*region.source*/","*region.kernel*/",
               "*region.redirects*/","*region.hints*/","/*}else{*/","\u{85}","\t","\r"];
    let mut seed=0xb0649e15u32;
    let mut next=||{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed>>8) as usize
    };
    let mut dst=[0u8;1024];
    let choices=["fallback","aliases","single","redirect","integrity"];
    let quiet=std::panic::take_hook();
    std::panic::set_hook(Box::new(|p|{
        if !p.to_string().contains("route alternative"){eprintln!("{p}");}
    }));
    let mut generated=0;
    let mut overlaps_built=0;
    for i in 0..1_000_000u32 {
        let mut path=String::new();
        let mut file=String::new();
        for _ in 0..next()%9 {path.push_str(atoms[next()%atoms.len()]);}
        for _ in 0..next()%6 {file.push_str(atoms[next()%atoms.len()]);}
        if i%7==0 {file=path.clone();}
        let n=web_regions_sri(path.as_bytes(),&mut dst).unwrap();
        assert_eq!(&dst[..n as usize],sri(&path).as_bytes(),"path {path:?}");
        let a=Files::from([(path.clone(),vec![])]);
        let b=Files::from([(file.clone(),vec![])]);
        assert_eq!(web_regions_overlap(path.as_bytes(),file.as_bytes()).unwrap(),overlaps(&a,&b) as i32,"{path:?} {file:?}");
        let template=path.match_indices(&file).collect::<Vec<_>>();
        let expected=if template.len()==1 {template[0].0 as i64} else {-3};
        assert_eq!(web_regions_template(path.as_bytes(),file.as_bytes()).unwrap(),expected,"{path:?} {file:?}");

        let flags=i%32;
        let mut text=path.clone();
        let choice=choices[next()%5];
        if i%2==0 {
            text.push_str(&format!("/*{choice}{{*/{file}/*}}else{{*/{path}/*}}{choice}*/"));
        } else {
            for j in (0..5).rev() {
                if next()%3==0 {continue;}
                let choice=choices[j];
                text=format!("/*{choice}{{*/{text}/*}}else{{*/{file}/*}}{choice}*/");
            }
        }
        if i%257==0 {text.push_str("/*single{*/");}
        if i%263==0 {text.push_str("/*aliases{*/yes/*}else{*/");}
        let expected=std::panic::catch_unwind(||loader_template(&text,flags&1!=0,flags&2!=0,flags&4!=0,flags&8!=0,flags&16!=0));
        let rc=web_regions_alternatives(text.as_bytes(),flags,&mut dst).unwrap();
        match expected {
            Err(_)=>assert_eq!(rc,-3,"unreported malformed template {i} {text:?}"),
            Ok(want)=>assert_eq!(dst.get(..rc as usize),Some(want.as_bytes()),"alternative {i} {text:?}")
        }
        generated+=1;
        let redirects=i&1!=0;
        let row=(i&2!=0).then_some("0");
        let hints=if i&4!=0 {"hints"} else {""};
        let mut src=path.clone();
        let mut order=vec![0,2];
        if row.is_some() {order.insert(if redirects {1} else {2},1);}
        if redirects {order.extend([3,4]);}
        let index=next()%order.len();
        match next()%5 {
            0=>{order.remove(index);}
            1=>order.push(order[index]),
            2=>order.swap(0,index),
            _=>{}
        }
        if i%5==0 {
            // Deliberately start both copies of one slot on the preceding
            // closing slash. Walk every slot position after the data marker.
            order=vec![0,2];
            if row.is_some() {order.insert(if redirects {1} else {2},1);}
            if redirects {order.extend([3,4]);}
            let shared=1+next()%(order.len()-1);
            for (j,op) in order.into_iter().enumerate() {
                if j==shared {
                    src.push_str(&markers[op][1..]);
                    if i%3!=0 {src.push_str(&markers[op][1..]);}
                } else {
                    src.push_str(markers[op]);
                }
            }
            overlaps_built+=1;
        } else {
            for op in order {src.push_str(markers[op]);src.push_str(&file);}
        }
        let data=markers[next()%markers.len()];
        let expected=loader_from(&src,&path,data,hints,row,redirects);
        let mut info=[0u32];
        let n=web_regions_loader_from(src.as_bytes(),path.as_bytes(),data.as_bytes(),hints.as_bytes(),
            row.unwrap_or("").as_bytes(),row.is_some(),redirects,&mut dst,&mut info).unwrap();
        match expected {
            Ok(s)=>assert_eq!(Some(s.as_bytes()),dst.get(..n as usize),"seed {i} {src:?}"),
            Err(e)=>{
                assert_eq!(n,-3,"{src:?}");
                let count=web_regions_loader_error(info[0],&mut dst).unwrap();
                assert_eq!(Some(e.as_bytes()),dst.get(..count as usize),"seed {i} {src:?}");
            }
        }
    }
    for byte in 0u8..=255 {
        let raw=[byte];
        assert_eq!(web_regions_sri(&raw,&mut dst).unwrap()==-2,std::str::from_utf8(&raw).is_err());
    }
    std::panic::set_hook(quiet);
    assert!(overlaps_built>0);
    println!("{generated} {overlaps_built}");
}
