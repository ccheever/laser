use super::{k,chunk_api};
use crate::published::{flat,unflat,Files};

struct Doc{file:String}
fn compare_doc(files:&Files,tx_docs:&[Doc])->bool {
    // DEFER
    defer_nav
}
fn patched(doc:&Doc,patched:&str,map_markup:String)->Result<(String,usize),String>{
    // SPLICE
    Ok((out,insert_at))
}

pub fn compare(){
    let mut dst=[0u8;1024];
    let mut seed=0x12568a8eu32;
    let (mut deferred,mut missing,mut refused,mut spliced)=(0,0,0,0);
    let mut steps=0;
    for i in 0..250_000{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let file=match i%6{0=>"".to_owned(),1=>"名/é".to_owned(),2=>"a".to_owned(),
            3=>"a/b".to_owned(),4=>"a\0b".to_owned(),_=>format!("p{seed}")};
        let doc=Doc{file:file.clone()};
        let mut files=Files::from([("a/bc".into(),vec![0,255]),("z".into(),vec![])]);
        let marker=b"/*tx.cold.nav*/";
        match seed%5{
            0=>(),
            1=>{files.insert(file.clone(),[marker.as_slice(),&[255]].concat());}
            2=>{files.insert(file.clone(),vec![]);}
            _=>{files.insert(file.clone(),marker.to_vec());}
        }
        let bytes=flat(&files);
        let want=compare_doc(&files,std::slice::from_ref(&doc));
        let actual=k::web_transaction_files_nav(&bytes,file.as_bytes(),&[file.len() as u32]).unwrap();
        assert_eq!(actual,i64::from(want));
        if want{deferred+=1;}
        let n=k::web_transaction_files_read(&bytes,file.as_bytes(),&mut dst).unwrap();
        if let Some(body)=files.get(&file){
            assert_eq!(n,body.len() as i64);
            assert_eq!(&dst[..n as usize],body);
        }else{
            missing+=1;
            assert_eq!(n,-4);
            let n=k::web_transaction_files_error(true,file.as_bytes(),&mut dst).unwrap();
            assert_eq!(&dst[..n as usize],b"Missing tx document");
        }
        let src=format!("export default {seed}");
        let other=if i%3==0{src.as_str()}else{"export default null"};
        let both=format!("{src}{other}");
        let mut paths=[0;108];
        let mut expected=files.clone();
        for (j,source) in [src.as_str(),other].into_iter().enumerate(){
            let path=format!("regions/{}.js",chunk_api::digest(source.as_bytes()));
            expected.insert(path.clone(),source.as_bytes().to_vec());
            paths[j*54..j*54+54].copy_from_slice(path.as_bytes());
        }
        let mut got=[0;108];
        let n=k::web_transaction_files_modules(&bytes,both.as_bytes(),
            &[src.len() as u32,both.len() as u32],&mut got,&mut dst).unwrap();
        assert_eq!(got,paths);
        assert_eq!(unflat(&dst[..usize::try_from(n).unwrap()]),expected);
        let sep=["","</head>","<script>(()=>{","</head></head>","<script>(()=>{</head><script>(()=>{"][i%5];
        let html=format!("λ{seed}{sep}end");
        let tag=format!("α{seed}");
        let attach=i%4!=0;
        let mut span=[u32::MAX;2];
        let n=k::web_transaction_files_publish(&bytes,file.as_bytes(),html.as_bytes(),tag.as_bytes(),attach,&mut span,&mut dst).unwrap();
        let answer=if attach{patched(&doc,&html,tag.clone())}else{Ok((html,0))};
        match answer{
            Ok((text,at))=>{
                files.insert(file,text.into_bytes());
                assert_eq!(span,[at as u32,(at+if attach{tag.len()}else{0}) as u32]);
                assert_eq!(unflat(&dst[..usize::try_from(n).unwrap()]),files);
                if attach{spliced+=1}
            },
            Err(msg)=>{
                assert_eq!(n,-4);
                assert_eq!(span,[u32::MAX;2]);
                let size=k::web_transaction_files_error(false,file.as_bytes(),&mut dst).unwrap();
                assert_eq!(&dst[..size as usize],msg.as_bytes());
                refused+=1;
            }
        }
        steps+=4;
    }
    println!("{}",serde_json::json!({"steps":steps,"missing":missing,"deferred":deferred,
        "spliced":spliced,"no_anchor":refused}));
}
