#[path="compiled/queue.rs"]
mod k;
fn main() {
    let mut seed = 0x2175e41u64;
    let mut draw = |n:usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % n
    };
    let atoms=["", "x", "x\n", "branch refs/heads/main", "\nbranch refs/heads/main\r\n",
        "\r\n", "leaf", "λ", "\0", "/Cargo.toml", "Cargo.toml","/","loop/tables/units/",
        "copied/",".toml","loop/src/hourly/replay-ceilings.toml", "loop/tables/revision.toml",
        "loop/tables/privacy-exemptions.toml","loop/tables/units.toml","loop/tables/replay-ceilings.toml",
        "merge","union","loop/tables/recorded.jsonl","loop/src/hourly/recorded.jsonl"];
    let mut events=[0;512];
    let mut raw=[0;1024];
    let mut dst=[0;4096];
    let mut pool=[0;1024];
    let mut count=0;
    for i in 0..1_000_000 {
        let values:Vec<_>=(0..draw(8)).map(|_|atoms[draw(atoms.len())]).collect();
        let s=values.join(if i%2==0{"\0"}else{""});
        let actual=k::lo_queue_tree(s.as_bytes()).unwrap();
        assert_eq!(actual,s.lines().next().map_or(u32::MAX,|l|l.len() as u32),"{s:?}");
        assert_eq!(k::lo_queue_checked_out(s.as_bytes()).unwrap(),s.lines().any(|l|l=="branch refs/heads/main"),"{s:?}");
        let mode=(i%5) as u32;
        let mut cursor=[0;5];
        let mut fields=s.split_terminator('\0');
        let mut seen=[false;3];
        while let Some(path)=fields.next(){
            let replay=["loop/src/hourly/replay-ceilings.toml","loop/tables/replay-ceilings.toml"].contains(&path);
            let record=["loop/src/hourly/recorded.jsonl","loop/tables/recorded.jsonl"].contains(&path);
            let mut tag=1;
            match mode {
                0 if !replay=>continue,
                1=>{
                    tag=if ["loop/tables/revision.toml","loop/tables/privacy-exemptions.toml"].contains(&path){1}
                    else if path=="loop/tables/units.toml" || path.starts_with("copied/")&&path.ends_with(".toml"){2}
                    else if path.strip_prefix("loop/tables/units/").and_then(|p|p.strip_suffix(".toml")).is_some_and(|p|!p.contains('/')){3}
                    else{continue};
                }
                3=>{
                    if fields.next().is_none(){break;}
                    if fields.next()!=Some("union"){continue;}
                    let alias=if record{1}else if replay{2}else{0};
                    if alias!=0 && std::mem::replace(&mut seen[alias],true){continue;}
                    tag+=alias as u32;
                }
                4 if path!="Cargo.toml" && !path.ends_with("/Cargo.toml")=>continue,
                _=>{}
            }
            assert_eq!(k::lo_queue_walk(mode,s.as_bytes(),&mut cursor).unwrap(),tag,"{mode} {s:?}");
            assert_eq!(path,&s[cursor[2] as usize..][..cursor[3] as usize]);
        }
        assert_eq!(k::lo_queue_walk(mode,s.as_bytes(),&mut cursor).unwrap(),0,"{mode} {s:?}");
        let key=["name", "'name'", "\"na\\u006de\"", "other"][draw(4)];
        let extra=[""," # comment","\nversion='1.0.0'","\r\n[dependencies]"," \t"][draw(5)];
        let v=match draw(8){
            0=>"".to_owned(),1=>"true".into(),2=>"[1,2]".into(),3=>"300".into(),
            4=>format!("{:?}",atoms[draw(atoms.len())]),
            5=>format!("'pkg-{}'",draw(10000)),
            6=>"\"\"\"multi\nline\"\"\"".into(),_=>"'δ'".into()
        };
        let doc=match draw(5){
            0=>format!("package.{key}={v}{extra}"),
            1=>format!("[workspace.package]\n{key}={v}{extra}"),
            2=>format!("package={{ {key}={v} }}{extra}"),
            3=>format!("[[package]]\r\n{key} = {v}{extra}"),
            _=>format!("[package]\n{key} = {v}{extra}"),
        };
        let mut rows=[0;8];
        let status=k::lo_queue_manifest(doc.as_bytes(),b"dir",&mut events,&mut raw,&mut rows,&mut pool,&mut dst).unwrap();
        match toml::from_str::<toml::Value>(&doc){
            Ok(table)=>{
                let name=table.get("package").and_then(|t|t.get("name")).and_then(|n|n.as_str());
                assert_eq!(status,name.is_some() as u64,"{doc:?}");
                if let Some(name)=name{
                    let word=k::lo_queue_package(&rows,&pool,name.as_bytes()).unwrap();
                    assert_eq!(word,((name.len() as u64)<<32)|3,"{doc:?}");
                    assert_eq!(&pool[name.len()..][..3],b"dir");
                }
            }
            Err(e)=>{
                assert_eq!(status>>32,1,"{doc:?}");
                assert_eq!(&dst[..status as u32 as usize],e.to_string().as_bytes(),"{doc:?}");
            }
        }
        count+=1;
    }
    println!("{count}");
}
