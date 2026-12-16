#![allow(dead_code,unused_imports)]
use std::{path::{Path,PathBuf},ffi::OsStr,os::unix::ffi::OsStrExt};
mod fs_ffi {include!("abi/server.rs");}
include!("packet.rs");
include!("path.rs");
include!("args_reference.rs");

fn compare_path(i:usize,r:usize) {
    let choices:&[&[u8]]=&[b"",b".",b"..",b"foo",b"bar",b"foo.",b"\0",b"abc\xff",b"Foo",b"a\0z",b"b",b"/root",b".forma",b"file.forma",b"file.contract",b".contract"];
    let path=|x:usize| {
        let mut s=Vec::new();
        for j in 0..x%5+1 {
            if j>0 {s.push(b'/')}
            s.extend(choices[(x>>(4*j+3))%choices.len()]);
        }
        PathBuf::from(OsStr::from_bytes(&s))
    };
    let a=path(r);
    let b=path(r.rotate_left(11)^i);
    let ka=ordered_path(&a);
    let kb=ordered_path(&b);
    assert_eq!(ka.cmp(&kb),a.cmp(&b),"path #{i}: {a:?}, {b:?}");
    for root in [false,true] {
        let dir=r&4==0;
        let want=if root {
            if dir {1} else if a.extension().is_some_and(|e| e=="contract"){0}else{2}
        }else if a.extension().is_some_and(|e|e=="forma"){0}else if dir{1}else{3};
        assert_eq!(fs_ffi::cli_forma_design(extension_bytes(&a),dir,root).unwrap(),want,"design #{i}: {a:?}");
    }
    let mut svgs=vec![(a.clone(),"x",None),(b.clone(),"ab",Some(a.clone())),(a.clone(),"x",Some(b.clone())),(a,"x",None),(b,"ab",None)];
    let actual=svg_order(&svgs);
    svgs.sort_unstable();
    svgs.dedup();
    assert_eq!(actual,svgs,"svg #{i}: {r}");
}

fn main(){
    let count:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed=0xbad1731u64;
    let mut done=0usize;
    for (name,css) in [("param.x","x"),("param.","y"),("gap","12px"),("ink","#0099ff"),("m.β","☃"),("p","")] {
        let line=reference_line(name,css);
        let hex=|s:&str| s.bytes().map(|x|format!("{x:02x}")).collect::<String>();
        std::println!("{}:{}:{}",hex(name),hex(css),hex(&line));
    }
    for (kinds,total,axes,tuples) in [(vec![],0,0,0),(vec![],1,1,1),(vec!["icon"],1,2,1),(vec!["length"],2,1,3),
        (vec!["length","icon","x"],2,11,125),(vec!["icon2","ico","icon"],14,0,usize::MAX)] {
        let hex=|s:&[u8]|s.iter().map(|x|format!("{x:02x}")).collect::<String>();
        std::println!("{} {total} {axes} {tuples} {}",hex(&packet(0,0,&kinds)),hex(reference_count(&kinds,total,axes,tuples).as_bytes()));
    }
    let words=["check","eval","ir","fmt","gen","import","import-plan","export","serve","unknown","--help","--stdio","-h","--mode","-o","--check","css","", "p", "💡","a=b","z.forma","--"];
    let modes=["a","a=","a=0","b=1","0==","=","c=β","d=\n",","," ",", ", "","a=1,b=1","☃=1","c=d","p=2"];
    for i in 0..count {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let r=(seed>>16) as usize;
        let args=(0..(r%7)).map(|j|words[((r>>(6*j+4))+i)%words.len()].to_string()).collect::<Vec<_>>();
        let raw=packet(0,0,&args.iter().map(String::as_str).collect::<Vec<_>>());
        let mut ids=[0;2];
        let tag=fs_ffi::cli_forma_run(&raw,&mut ids).unwrap();
        let want=reference_args(&args);
        assert_eq!(tag,want.0,"argv #{i}: {args:?}");
        if let Some(file)=want.1 {
            assert_eq!(args.get(ids[0] as usize),Some(&file),"path #{i}: {args:?}");
            if tag!=5 {assert_eq!(args.get(ids[1] as usize),want.2.as_ref(),"option #{i}: {args:?}");}
        }
        let mut input=String::new();
        for j in 0..(r%9) { input.push_str(modes[(r>>(4*j+3))&15]); }
        let mut rows=[0;64];
        let actual=fs_ffi::cli_fs_modes(input.as_bytes(),&mut rows).unwrap();
        let answer=reference_modes(&input);
        if let Some(pins)=answer.0 {
            assert_eq!(actual,pins.len() as i64,"mode #{i}: {input:?}");
            for (idx,(a,b)) in pins.iter().enumerate() {
                let row=&rows[idx*3..];
                assert_eq!((&input[row[0] as usize..row[1] as usize],&input[1+row[1] as usize..row[2] as usize]),(*a,*b),"pin #{i}: {input:?}");
            }
        }else{
            assert_eq!(actual,-3,"refusal #{i}: {input:?}");
            assert_eq!(&input[rows[0] as usize..rows[1] as usize],answer.1,"refusal span #{i}: {input:?}");
        }
        compare_path(i,r);
        check_diagnostics(i,r);
        let token=if i%3==0 {format!("param.{r}")}else{format!("token.{r}")};
        let want=reference_line(&token,&input);
        let mut dst=[0;256];
        let n=fs_ffi::cli_fs_eval(token.as_bytes(),b"param.",input.as_bytes(),true,&mut dst).unwrap();
        assert_eq!(n,want.len() as i64,"eval #{i}: {token:?} {input:?}");
        assert_eq!(&dst[..n as usize],want.as_bytes(),"eval #{i}: {token:?} {input:?}");
        let flags=(0..r%8).map(|k|((r>>(k+4))&1) as u8).collect::<Vec<_>>();
        let tokens=i%5==0;
        let plan=reference_ir(tokens,&flags);
        assert_eq!(fs_ffi::cli_fs_ir_plan(tokens,&flags).unwrap(),plan,"IR #{i}: {flags:?}");
        let formatted=if r&2==0 {&input} else {&token};
        let check=i%3==1;
        assert_eq!(fs_ffi::cli_fs_format(input.as_bytes(),formatted.as_bytes(),check).unwrap(),reference_fmt(formatted,&input,check),"fmt #{i}: {input:?}");
        done+=1;
    }
    for entry in ["cli_forma_run","cli_fs_modes","cli_fs_leaf","cli_forma_design","cli_fs_path_key","cli_forma_svgs","cli_fs_eval","cli_fs_ir_plan","cli_fs_format","cli_fs_counted","cli_fs_profiled","cli_fs_refusals"] {
        std::println!("{entry} {done}");
    }
}

fn check_diagnostics(i:usize,r:usize) {
    let choices=["icon","length","x","ico","icon2","icon","color",""];
    let kinds=(0..r%7).map(|j|choices[(r>>(j*3+2))&7]).collect::<Vec<_>>();
    let (total,axes,tuples)=(kinds.len()+(r>>2)%6,(r>>10)%7,if i%11==0 {1}else{r});
    let answer=reference_count(&kinds,total,axes,tuples);
    let mut dst=[0;160];
    let p=packet(0,0,&kinds);
    let n=fs_ffi::cli_fs_counted(&p,total as u64,axes as u64,tuples as u64,&mut dst).unwrap();
    assert_eq!(n,answer.len() as i64,"count #{i}: {kinds:?}, {r}");
    assert_eq!(&dst[..n as usize],answer.as_bytes(),"count #{i}: {kinds:?}, {r}");
    let src=["","a\n","color(--"," color(--a)\r\nb","xcolor(--\n\ncolor(--b)", "color(-\n-", "x\r\ncolor(--","color(--a)\ncolor(--b)\n"][(r>>4)&7];
    let rows=(0..r%5).map(|j|1+((r>>(j*2+7))&3) as u32).collect::<Vec<_>>();
    assert_eq!(fs_ffi::cli_fs_profiled(src.as_bytes(),&rows).unwrap_or_else(|err|panic!("profile #{i}: {src:?} {rows:?} {err:?}")),reference_profile(src,&rows),"profile #{i}: {src:?} {rows:?}");
    let files=["app.forma","xapp.forma","app.forma/.","//app.forma/","a/app.forma/..","a/app.forma","", "appXforma"];
    let paths=(0..r%8).map(|j|Path::new(files[(r>>(j*3+5))&7])).collect::<Vec<_>>();
    let mut data=Vec::new();
    let ends=paths.iter().map(|p|{data.extend_from_slice(p.as_os_str().as_encoded_bytes());data.len() as u32}).collect::<Vec<_>>();
    let mut ids=[0;8];
    let n=fs_ffi::cli_fs_refusals(&data,&ends,&mut ids).unwrap();
    let actual=if n== -2{Err(())}else{Ok(ids[..usize::try_from(n).unwrap()].to_vec())};
    assert_eq!(actual,reference_partition(&paths),"partition #{i}: {paths:?}");
}
