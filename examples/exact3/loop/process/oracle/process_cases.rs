// Generated test in the unmodified process module. No command is spawned.
#[test]
fn lo_generated_process() {
    use crate::lo_generated_k::ffi as k;
    use std::os::unix::ffi::OsStrExt;
    let mut seed=0x75ed1d75u32;
    let mut events=vec![0;2048];
    let mut text=vec![0;1024];
    let mut output=vec![0;1024];
    let mut checks=std::collections::BTreeMap::new();
    let mut refused=std::collections::BTreeMap::new();
    let mut misses=std::collections::BTreeMap::new();
    let mut first=std::collections::BTreeMap::new();
    let mut check=|entry:&'static str,i:u32,doc:&[u8],ok:bool,want:&[u8],got:&[u8]|{
        *checks.entry(entry).or_insert(0usize)+=1;
        if !ok {*refused.entry(entry).or_insert(0usize)+=1;}
        if got!=want {
            *misses.entry(entry).or_insert(0usize)+=1;
            first.entry(entry).or_insert_with(||format!("case {i} {doc:?} Rust {want:?} K {got:?}"));
        }
    };
    for i in 0..1_000_000u32 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n=seed.to_string();
        let byte=(i/20) as u8;
        let mut doc=match i%20 {
            0=>format!("include='f{n}'"),
            1=>format!("include=['{n}', '/{n}', '']"),
            2=>format!("include=[{{path='x{n}',optional=true}},'é{n}']"),
            3=>format!("[[include]]\npath='d/{n}'\n[[include]]\npath='b'"),
            4=>format!("include={n}"),
            5=>format!("include=['{n}',{{optional=false}}]"),
            6=>format!("include=['{n}'"),
            7=>format!("include=[]\n[toolchain]\nchannel='  {n}  '"),
            8=>format!("include='?'\ntoolchain.channel='v{n}'"),
            9=>format!("toolchain.channel='nightly-{n}'"),
            10=>format!("[toolchain]\nchannel={n}"),
            11=>format!("toolchain.channel=\"  {n}\\t\""),
            12=>format!("toolchain.channel='?{n}'"),
            13=>format!("include.path='p{n}'\n[toolchain]\nchannel='stable'"),
            14=>format!("[toolchain]\nchannel='x{n}'\nchannel='x'"),
            15=>format!("include='''a\nb{n}'''"),
            16=>format!("include=\"\\u00e9{n}\""),
            17=>format!("include={{path={n}}}"),
            18=>format!("# {n}\ninclude = [\n  'x', # hello\n  'y',\n]"),
            _=>format!("key=[[[{n}]]]\ntoolchain.channel=' '"),
        }.into_bytes();
        if let Some(at)=doc.iter().position(|&x|x==b'?'){doc[at]=byte;}
        let table=std::str::from_utf8(&doc).ok().and_then(|v|v.parse::<toml::Table>().ok());
        let expected=table.as_ref().ok_or(-83_i64).and_then(|table| {
            // PINNED_NAMED
            includes.ok_or(-84)
        });
        let size=k::lo_process_includes(&doc,b"/top/config",19,&mut output,&mut events,&mut text).unwrap();
        let reason=match std::str::from_utf8(&doc) {
            Err(e)=>Some(e.to_string()),
            Ok(text)=>match text.parse::<toml::Table>() {
                Err(e)=>Some(e.to_string()),
                Ok(_) if expected.is_err()=>Some("include names a path, a list of paths or tables with a path".into()),
                _=>None,
            }
        };
        let mut rendered=[0;1024];
        let path=[b'f',byte];
        let cause=reason.as_deref().unwrap_or("denied");
        let want=format!("{}: {cause}; Cargo reads this configuration, so it must be a readable file",String::from_utf8_lossy(&path));
        let (tag,input)=if size<0 {((-size) as u64,doc.as_slice())} else {(82,b"denied".as_slice())};
        let rendered_len=k::lo_process_config_error(tag,&path,input,&events,&mut rendered).unwrap();
        check("config_error",i,&doc,reason.is_none(),want.as_bytes(),&rendered[..rendered_len as usize]);
        let mut frames=vec![];
        let ok=expected.is_ok();
        match expected {
            Err(code)=>frames.extend(code.to_le_bytes()),
            Ok(items)=>for name in items.into_iter().rev() {
                let start=19+frames.len() as u32;
                frames.extend(Path::new("/top").join(name).as_os_str().as_bytes());
                frames.extend(start.to_le_bytes());
                frames.push(2);
            }
        }
        let actual=if size<0 {size.to_le_bytes().to_vec()} else {output[..size as usize].to_vec()};
        check("includes",i,&doc,ok,&frames,&actual);
        let pin=std::str::from_utf8(&doc).ok().and_then(|v|toml::from_str::<toml::Value>(v).ok());
        let channel=pin.as_ref().ok_or(-1_i64).and_then(|v|v.get("toolchain")
            .and_then(|t|t.get("channel")).and_then(|c|c.as_str()).map(str::trim).ok_or(-2));
        let size=k::lo_process_channel(&doc,true,&mut events,&mut text,&mut output).unwrap();
        let want=match channel {Ok(v)=>v.as_bytes().to_vec(),Err(code)=>code.to_le_bytes().to_vec()};
        let got=if size<0 {size.to_le_bytes().to_vec()} else {output[..size as usize].to_vec()};
        check("channel",i,&doc,channel.is_ok(),&want,&got);
        let name=match i%10 {
            0=>format!("+{n}"),1=>format!("-{n}"),2=>format!("0{n}"),3=>format!("{n} "),
            4=>format!("000000000000000000000000{n}"),5=>format!("{n}é"),
            6=>format!("{n}+"),7=>format!("++{n}"),8=>format!("{}+{}",seed%10000,i%1000),_=>n.clone()
        };
        let pid=name.parse::<i32>().ok().filter(|&n|n>0).unwrap_or(0) as u32;
        let got=k::lo_process_pid(name.as_bytes()).unwrap();
        check("pid",i,name.as_bytes(),pid!=0,&pid.to_le_bytes(),&got.to_le_bytes());
        let mut raw=match i%5 {
            0=>format!(" now {} token{n}","x".repeat(85)).into_bytes(),
            1=>format!("then {n}").into_bytes(),2=>vec![],3=>vec![0xe2,0x82],_=>vec![0xf0,byte,0x88]
        };
        if i%5!=2 {raw.extend(seed.to_le_bytes());}
        let lossy=String::from_utf8_lossy(&raw);
        let count=k::lo_process_lossy(&raw,&mut output).unwrap() as usize;
        check("lossy",i,&raw,true,lossy.as_bytes(),&output[..count]);
        let end=(seed as usize)%(raw.len()+1);
        let cut=k::lo_process_log_prefix(&raw[..end],end==raw.len()).unwrap() as usize;
        let first=k::lo_process_lossy(&raw[..cut],&mut output).unwrap() as usize;
        let next=k::lo_process_lossy(&raw[cut..],&mut output[first..]).unwrap() as usize;
        check("split_log",i,&raw,true,lossy.as_bytes(),&output[..first+next]);
        let plain=std::str::from_utf8(&raw);
        let sz=k::lo_process_channel(&raw,false,&mut events,&mut text,&mut output).unwrap();
        let got=if sz<0 {vec![255]} else {output[..sz as usize].to_vec()};
        check("plain_channel",i,&raw,plain.is_ok(),plain.map(|s|s.trim().as_bytes()).unwrap_or(&[255]),&got);
        let token=if seed&1==0 {"token"} else {""};
        let started=if seed&2==0 {"now"} else {""};
        let line=lossy.trim();
        let want=if line.is_empty(){0}else{1+(line.starts_with(started)&&line.contains(token)) as u32};
        let got=k::lo_process_identity(&raw,token.as_bytes(),started.as_bytes()).unwrap();
        check("identity",i,&raw,want==2,&want.to_le_bytes(),&got.to_le_bytes());
        let limit=seed as usize%110;
        let at=k::lo_process_tail(lossy.as_bytes(),limit as u64).unwrap() as usize;
        check("tail",i,&raw,true,tail(&lossy,limit).as_bytes(),&lossy.as_bytes()[at..]);
        let key=match i%4 {0=>format!("CARGO_TARGET_{n}_RUNNER"),1=>format!("CARGO_TARGET_{n}_RUNNER!"),
            2=>format!("RUSTC_{n}"),_=>format!("RUSTFLAGS{n}")};
        let got=k::lo_process_scrubbed(key.as_bytes()).unwrap();
        check("scrub",i,key.as_bytes(),true,&[scrubbed(&key) as u8],&[got as u8]);
        let reason=format!("{}{n}",["budget-exceeded","machine-limit:","interrupted","budget-exceede",""][i as usize%5]);
        let want=stopped(&reason) as u32+command_output(Err(reason.clone())).is_ok() as u32;
        let got=k::lo_process_reason(reason.as_bytes()).unwrap();
        check("reason",i,reason.as_bytes(),true,&want.to_le_bytes(),&got.to_le_bytes());
        // command_output against K's shared Output row (span 0 is the error).
        let want=match command_output(Err(reason.clone())) {
            Ok(o)=>format!("{:?}",(o.success,o.timed_out,o.code,o.log==reason,o.elapsed_ms,o.cpu_ms)),
            Err(e)=>format!("err {}",e==reason),
        };
        let mut row=[7u64;6];
        let got=match k::lo_process_command_output(reason.as_bytes(),&mut row).unwrap() {
            0=>format!("err {}",row==[7;6]),
            _=>format!("{:?}",(row[0]!=0,row[1]!=0,(row[2]!=u32::MAX as u64).then_some(row[2] as i32),row[3]==0,row[4],row[5])),
        };
        check("command_output",i,reason.as_bytes(),want.starts_with('('),want.as_bytes(),got.as_bytes());
        let path=match i%9 {
            0=>format!(" /tools/{n}/bin/cargo\n"),1=>format!("/tools/{n}/./bin//cargo"),
            2=>format!("rel/{n}/bin/cargo"),3=>format!("/{n}/cargo"),
            4=>format!("/tools/{n}:next/bin/cargo"),5=>format!("/tools/{n}/bin/./cargo"),
            6=>format!("/tools/{n}/../bin/cargo"),7=>format!("/tools/{n}//bin/cargo"),
            _=>format!("/tools/{n}/bin/cargo"),
        };
        let root=match i%10 {
            0=>format!("/a/./{n}///"),1=>format!("././{n}/."),2=>format!("a//{n}/./b"),
            3=>format!("{n}/../b"),4=>format!(".//{n}/./."),5=>format!("//{n}/a"),
            6=>"".to_string(),7=>"///".to_string(),8=>"./.".to_string(),_=>format!("./{n}")
        };
        let cargo=match i%4 {0=>None,1=>Some(""),2=>Some("/ab"),_=>Some("c/../d")};
        let home=(i%3!=0).then_some(root.as_str());
        let result=cargo.map(|h|Path::new(&root).join(h)).or_else(||home.map(|v|Path::new(v).join(".cargo")));
        let count=k::lo_process_home(root.as_bytes(),cargo.unwrap_or("").as_bytes(),home.unwrap_or("").as_bytes(),
            cargo.is_some(),home.is_some(),&mut output).unwrap();
        assert_eq!(count!=0,result.is_some(),"home {i}");
        check("home",i,root.as_bytes(),result.is_some(),
            result.as_deref().unwrap_or(Path::new("")).as_os_str().as_bytes(),&output[..count.saturating_sub(1) as usize]);
        // PINNED_MICROS
        let user=libc::timeval{tv_sec:seed.into(),tv_usec:(i%1000000) as _};
        let system=libc::timeval{tv_sec:i.into(),tv_usec:(seed%1000000) as _};
        let elapsed=k::lo_process_usage(seed.into(),i.into(),i.into(),(seed%1000000).into()).unwrap();
        check("usage",i,&seed.to_le_bytes(),true,&(micros(user)+micros(system)).to_le_bytes(),&elapsed.to_le_bytes());
        let mut wire=(root.len() as u64).to_le_bytes().to_vec();
        wire.extend([0;8]);
        wire.extend(root.as_bytes());
        let mut state=[0;48];
        let mut store=[0;1024];
        let mut op=k::lo_process_step(0,5,&wire,&mut state,&mut store,&[]).unwrap();
        let mut walked=Vec::new();
        let mut wanted=Vec::new();
        for dir in Path::new(&root).ancestors() {
            for leaf in ["config","config.toml"] {
                wanted.extend(dir.join(".cargo").join(leaf).as_os_str().as_bytes());
                wanted.push(0);
            }
        }
        while op!=0 {
            assert_eq!(op,6,"case {i} {root}");
            walked.extend(&store[state[7] as usize..][..state[8] as usize]);
            walked.push(0);
            let reply=[state[1],0,1,state[2],state[3],0];
            op=k::lo_process_step(1,5,&wire,&mut state,&mut store,&reply).unwrap();
        }
        check("ancestors",i,root.as_bytes(),true,&wanted,&walked);
        let p=Path::new(path.trim());
        let regular=i%11!=0;
        let inherited=if i%3==0 {""}else{"/usr/bin::/bin"};
        let expected=p.parent().filter(|_|p.is_absolute() && regular).ok_or(0u64)
            .and_then(|bin|bin.parent().and_then(Path::file_name).map(|tc|(bin,tc)).ok_or(1))
            .and_then(|(bin,tc)|std::env::join_paths(std::iter::once(bin.to_owned())
                .chain(std::env::split_paths(inherited))).map(|v|(v,tc)).map_err(|_|2));
        let actual=k::lo_process_resolve(path.as_bytes(),inherited.as_bytes(),regular,&mut output).unwrap();
        let mut want=vec![];
        let valid=expected.is_ok();
        let mut bindings=[0;1024];
        let bound=k::lo_process_environment(actual,&output,&mut bindings).unwrap();
        let environment=match &expected {
            Err(0)=>b"rustup which cargo did not resolve the pinned Cargo executable".to_vec(),
            Err(1)=>b"rustup which cargo returned no toolchain directory".to_vec(),
            Err(_)=>std::env::join_paths(["a:b"]).unwrap_err().to_string().into_bytes(),
            Ok((p,tc))=>{
                let mut command=Command::new("true");
                BlockingEnvironment{path:p.clone(),toolchain:tc.to_os_string()}.apply(&mut command);
                let mut expect=vec![];
                for name in ["PATH","RUSTUP_TOOLCHAIN","NO_COLOR","FORCE_COLOR"] {
                    let (_,value)=command.get_envs().find(|(key,_)|*key==name).unwrap();
                    if !expect.is_empty(){expect.push(0);}
                    expect.extend(name.as_bytes());
                    if let Some(v)=value {expect.push(b'=');expect.extend(v.as_bytes());}
                }
                expect
            }
        };
        assert_eq!(bound>0,valid,"environment {i} {path:?}");
        check("environment",i,path.as_bytes(),valid,&environment,&bindings[..bound.unsigned_abs() as usize]);
        let lengths=match expected {
            Err(code)=>code,
            Ok((path,tc))=>{
                want.extend(path.as_bytes());
                want.extend(tc.as_bytes());
                ((path.len() as u64)<<32)|tc.len() as u64
            }
        };
        want.extend(lengths.to_le_bytes());
        let mut got=output[..((actual>>32) as usize+if actual>3 {actual as u32 as usize} else {0})].to_vec();
        got.extend(actual.to_le_bytes());
        check("resolve",i,path.as_bytes(),valid,&want,&got);
        let pinned=(i%3!=0).then(||format!(" \t{lossy} \n"));
        // PINNED_ARGS
        let pin=pinned.as_deref().unwrap_or("").trim();
        let sz=k::lo_process_tool(2+pinned.is_some() as u32,pin.as_bytes(),&mut output).unwrap();
        check("tool",i,&raw,true,args.join("\0").as_bytes(),&output[..sz as usize]);
        let args=["cmd",n.as_str()];
        let success=i%3==0;
        let timed=i%3==1;
        let want=if timed {format!("budget-exceeded: {} was stopped with its process group",args.join(" "))}
            else if success {lossy.to_string()} else {format!("{}: {}",args.join(" "),lossy.trim())};
        let len=k::lo_process_capture_text(args.join("\0").as_bytes(),lossy.as_bytes(),success,timed,&mut output).unwrap();
        check("capture_text",i,&raw,success,want.as_bytes(),&output[..len as usize]);
        let err=process_error(std::io::Error::other(n.clone()),||lossy.to_string());
        let len=k::lo_process_io_error(lossy.as_bytes(),n.as_bytes(),false,false,0,&mut output).unwrap();
        check("io_error",i,&raw,true,err.as_bytes(),&output[..len as usize]);
        let cmd=shell_command(Path::new("."),&lossy);
        let args=std::iter::once(cmd.get_program()).chain(cmd.get_args()).map(|s|s.as_bytes()).collect::<Vec<_>>();
        let word=k::lo_process_shell(lossy.as_bytes(),&mut output).unwrap();
        let count=(word&0x7fffffffffffffff) as usize;
        let invalid=lossy.contains('\0');
        assert_eq!(word>>63,invalid as u64,"case {i} {raw:?}");
        check("shell",i,&raw,!invalid,&args.join(&0u8),&output[..count]);
    }
    let report=serde_json::json!({"checks":checks,"refusals":refused,"mismatches":misses,"first_difference":first});
    std::fs::write(std::env::var("LO_PROCESS").unwrap(),report.to_string()).unwrap();
}
