// Compare private stock functions directly in the reference crate. Seed 0xd109.
#[test]
fn lo_replay_generated() {
    use super::abi::*;
    let mut seed=0xd109u32;
    let mut totals=[0u64;6];
    let mut bytes=vec![0;64*1024];
    let mut row=[0u64;5];
    let mut info=[0;2];
    let mut rows=[0;40];
    let mut slots=[0;24];
    let mut progress=[0;4];
    let mut failures=[0;24];
    let mut index=[0;2];
    let mut emitted=vec![0;64000];
    let mut round=0;
    while round<1_000_000u32 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let seconds=match seed%16 {
            0=>"0".into(),1=>"86400".into(),2=>"-0".into(),3=>"1e309".into(),
            4=>"1e-320".into(),5=>"86400.0001".into(),6=>"18446744073709551616".into(),
            7=>"-1".into(),8=>"true".into(),_=>format!("{}.{:05}",seed%86401,round%100000),
        };
        let tag=match (seed>>12)%6{
            0=>"apportioned",1=>"unknown",_=>"measured"
        };
        let prep=match (seed>>9)%4 {0=>"null",1=>"\"\"",2=>"\"x\"",_=>"\"\\t\\\"🤝\""};
        let key=match (seed>>16)%8 {
            0=>"a\\nb",1=>"\\ud83d\\udc4b",2=>"\\u0000",3=>"a\\\"b",4=>"é",5=>"",_=>"a",
        };
        let mut s=match (seed>>20)%10 {
            0=>format!(r#"{{"command":"{key}{round}","seconds":{seconds},"build_seconds":0}}"#),
            1=>format!(r#"["{key}{round}",{prep},{seconds},0]"#),
            2=>format!(r#"["{key}{round}",{prep},{seconds},0,"{tag}"]"#),
            3=>format!(r#"{{"command":"{key}{round}","seconds":{seconds},"build_seconds":0,"command":"x"}}"#),
            4=>format!(r#"{{"build_seconds":{seconds},"seconds":1,"command":"{key}{round}"}}"#),
            _=>format!(r#"{{"evidence":"{tag}","seconds":{seconds},"build_prepare":{prep},"command":"{key}{round}","build_seconds":0.5}}"#)
        };
        if round%4096==1 {s=format!(r#"["{}",null,0,0]"#,"x".repeat(8192));}
        if round%4096==2 {s=format!("{}{}{}", "[".repeat(130),round,"]".repeat(130));}
        if round%29==0 {s.insert(1,'\n');}
        if round%13==0 {
            let mut raw=s.into_bytes();
            let pos=seed as usize%raw.len();
            raw[pos]=(round%256) as u8;
            s=match String::from_utf8(raw) {
                Ok(t)=>t,
                Err(err)=>{
                    let raw=err.as_bytes();
                    assert_eq!(lo_replay_decode(raw,&mut bytes,&mut row,&mut info).unwrap(),49);
                    assert_eq!(lo_replay_parse(raw,false,&mut bytes,&mut rows,&mut slots,&mut progress).unwrap(),49);
                    totals[5]+=1;
                    format!("{{\"command\":{round}}}")
                }
            };
        }
        let value=serde_json::from_str::<Timing>(&s);
        let status=lo_replay_decode(s.as_bytes(),&mut bytes,&mut row,&mut info).unwrap();
        assert_eq!(status==0,value.is_ok(),"decode {round} {s:?} returned {status}");
        if let Ok(t)=value {
            let field=|w:u64|{let i=(w>>32) as usize;&bytes[i..i+(w as u32) as usize]};
            assert_eq!(field(row[0]),t.command.as_bytes(),"{s}");
            assert_eq!((row[1]!=u64::MAX).then(||field(row[1])),t.build_prepare.as_deref().map(str::as_bytes),"{s}");
            assert_eq!(row[2..],[t.seconds.to_bits(),t.build_seconds.to_bits(),t.evidence as u64],"{s}");
            totals[0]+=1;
        }
        let mut count=0;
        let parsed=Timings::parse(&s,||count+=1);
        let code=lo_replay_parse(s.as_bytes(),false,&mut bytes,&mut rows,&mut slots,&mut progress).unwrap();
        assert_eq!(code==0,parsed.is_ok(),"parse {round} {s:?} returned {code}");
        assert_eq!(progress[0],count,"count {round} {s:?}");
        // Compact only an index the parser has published. On refusal, the
        // empty index is used for a second, independent missing-key check.
        let k=if code==0 {progress[1] as usize} else {0};
        let len=if code==0 {count as usize} else {0};
        assert!(lo_replay_compact(&bytes,&mut rows[..len*5],&mut slots[..k*3]).unwrap(),"{s:?}");
        let q=format!("missing-{round}");
        let mut pool=q.clone().into_bytes();
        let mut input=vec![q.len() as u64,u64::MAX,0,0,0].repeat(2);
        if let Ok(index)=&parsed{
            for v in index.values(){
                let mut add=|x:&str|{
                    let start=pool.len() as u64;
                    pool.extend(x.as_bytes());
                    start<<32|x.len() as u64
                };
                input.extend([add(&v.command),v.build_prepare.as_deref().map_or(u64::MAX,add),0,0,0]);
            }
        }
        let mut found=[0;10];
        let mut missing=[9;10];
        let absent=lo_replay_assign(&bytes,&rows[..5*k],&slots[..3*k],&pool,&input,&mut [0;30],
            &mut found,&mut missing).unwrap();
        assert_eq!((absent,missing[0],found[0],found[1]),(1,0,u32::MAX,u32::MAX),"{s:?}");
        for j in 0..k {assert_eq!(found[j+2],j as u32,"{s:?}");}
        if code==50 || code==51{
            let bits=rows[(count as usize-1)*5+2+(code-50) as usize];
            let n=lo_replay_diagnostic(code,FILE.as_bytes(),b"",count,progress[3],bits,false,&mut emitted).unwrap();
            assert_eq!(&emitted[..n as usize],parsed.as_ref().err().unwrap().as_bytes(),"{s:?}");
        }
        if let Ok(values)=parsed{
            assert_eq!(progress[1] as usize,values.values().count());
            for v in values.values() {
                let i=lo_replay_lookup(&bytes,&rows,&slots[..3*progress[1] as usize],v.command.as_bytes(),
                    v.build_prepare.as_deref().unwrap_or("").as_bytes(),v.build_prepare.is_some()).unwrap() as usize;
                assert_eq!(rows[i*5+2],v.seconds.to_bits(),"{s}");
            }
            totals[1]+=1;
        }
        let path=match seed%4 {
            0=>format!("copied/{round}.toml"),1=>format!("loop/tables/units/{round}/x.toml"),
            2=>format!("{round}/Cargo.lock"),_=>format!("loop/tables/units/{round}.toml")
        };
        let mask=is_data(&path) as u32+2*unit_file(&path) as u32+4*changes_replay_input(&path) as u32;
        assert_eq!(lo_replay_paths(path.as_bytes()).unwrap(),mask,"{path:?}");
        let base=if seed&2==0 {"x\n"}else{""};
        let branch=format!("{base}{s}\n");
        let output=if seed&1==0 {format!("{branch}{s}\n")} else {branch.clone()};
        let joined=round%2==0;
        let expected=if joined {concurrent_conflicts(base,&branch,&branch,&output,FILE)}else{appended(base,&output,FILE)};
        let n=lo_replay_conflicts(base.as_bytes(),branch.as_bytes(),branch.as_bytes(),output.as_bytes(),joined,
                                  &mut bytes,&mut rows,&mut slots,&mut failures).unwrap();
        assert_eq!(n as usize,expected.len(),"conflicts {round} {s:?}");
        totals[2]+=n as u64;
        let source=if seed&64==0 {&branch}else{&output};
        let next=if seed&128==0 {&branch}else{&output};
        let line=lo_replay_prefix(source.as_bytes(),next.as_bytes(),&mut index).unwrap();
        let common=source.split_terminator('\n').count();
        let retained=next.split_terminator('\n').count();
        assert_eq!(line as usize,if common<=retained{0}else{retained+1},"{s:?}");
        totals[3]+=(line!=0) as u64;
        let t=Timing{command:path,build_prepare:(seed&1!=0).then(||key.into()),
            seconds:seed as f64/1000.,build_seconds:0.,evidence:Evidence::Apportioned};
        let n=lo_replay_provisional(t.command.as_bytes(),key.as_bytes(),t.build_prepare.is_some(),
            false,0,seed as u64,&mut emitted).unwrap();
        assert_eq!(&emitted[..n as usize],serde_json::to_vec(&t).unwrap(),"{s:?}");
        totals[4]+=1;
        round+=1;
    }
    println!("REPLAY_GENERATED {round} {totals:?}");
}
