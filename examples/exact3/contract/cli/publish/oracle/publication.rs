mod reference {
    include!("../../src/publication.rs");
    pub fn capture(root:&Path){
        use serde_json::json;
        let stage=root.join("stage");
        let tx=Transaction{stage:stage.clone()};
        fs::create_dir_all(&stage).unwrap();
        fs::create_dir(stage.join(JOURNAL_PENDING)).unwrap();
        let result=tx.install(&root.join("app.plan"),&[],&[]);
        let meta=fs::symlink_metadata(stage.join(OWNER)).unwrap();
        println!("{}",json!(["install",result.is_err(),meta.is_file(),meta.len()]));
        fs::remove_dir_all(&stage).unwrap();
        for bits in 0u32..8 {
            let a=Artifact{path:PathBuf::from("/out/a\"b"),had_file:bits&1!=0,replace:bits&2!=0,
                slot:(bits&4!=0).then(||".exact-publication-test-0".into())};
            let journal=[a];
            let text=format!("{}{}",std::str::from_utf8(JOURNAL_HEADER).unwrap(),serde_json::to_string(&journal).unwrap());
            println!("{}",json!(["journal",bits,text]));
        }
        let out=root.join("file");
        for suffix in [".exact-publication",".exact-publication.lock"]{
            println!("{}",json!(["name",u32::from(suffix.ends_with("lock")),0,"file",publication_path(&out,suffix).file_name().unwrap().to_str()]));
        }
        for index in [0,1,9,10,999,4294967295usize] {
            println!("{}",json!(["name",3,index,"",owned(index)]));
            let a=Artifact{path:out.clone(),had_file:false,replace:false,slot:None};
            println!("{}",json!(["name",4,index,"",tx.slot(index,&a).file_name().unwrap().to_str()]));
        }
        for name in ["",".exact-publication-",".exact-publication-Az09-",".exact-publication--",
                     ".exact-publication-/",".exact-publication-.",".exact-publication-:","other",
                     ".exact-publication-@",".exact-publication-[",".exact-publication-_",
                     ".exact-publication-`",".exact-publication-{",".exact-publication-é"]{
            fs::create_dir_all(&stage).unwrap();
            let a=Artifact{path:absolute_file(&out).unwrap(),had_file:false,replace:false,slot:Some(name.to_owned())};
            let mut body=JOURNAL_HEADER.to_vec();
            serde_json::to_writer(&mut body,&[a]).unwrap();
            fs::write(stage.join("journal"),body).unwrap();
            println!("{}",json!(["slot",name,tx.read_journal().is_ok()]));
            fs::remove_dir_all(&stage).unwrap();
        }
        for (owner,rows) in [(false,vec![]),(true,vec![]),(false,vec![0,4]),(true,vec![0,4])] {
            for name in ["ready","journal","journal.pending","notes","owned-0","owned-1","owned-01","owned-",
                         "owned-2","0","00","1","2","4294967296","-1","+0","exact-publication.owner"] {
                fs::create_dir_all(&stage).unwrap();
                if owner {fs::write(stage.join(OWNER),[]).unwrap()}
                if name!=OWNER || !owner {fs::write(stage.join(name),[1]).unwrap()}
                let j:Vec<_>=rows.iter().map(|r|Artifact{path:out.clone(),had_file:false,replace:false,slot:(*r==4).then(||"external".into())}).collect();
                let slot=Slot::open(&stage).unwrap().unwrap();
                println!("{}",json!(["owned",owner,rows,name,tx.owned_stage(&slot,&j).is_ok()]));
                fs::remove_dir_all(&stage).unwrap();
            }
        }
        fs::remove_dir_all(root).unwrap();
    }
}
