// Included beside the private closure in a scratch copy of exact-loop.
#[test]
fn lo_dispatch_vectors() {
    use std::io::Write;
    let mut file = std::fs::File::create(std::env::var_os("LO_VECTORS").unwrap()).unwrap();
    let mut emit = |after: Vec<Vec<usize>>, starts: Vec<usize>| {
        let mut visits = 0;
        let keep = closure(&after, starts.iter().copied(), || visits += 1);
        writeln!(file, "{}", serde_json::json!(["closure", after, starts, keep, visits])).unwrap();
    };
    for size in [4, 32] {
        let mut after = vec![vec![]; size];
        after[0].push(1);
        emit(after, vec![0, 0]);
    }
    emit(vec![], vec![]);
    emit(vec![vec![1, 1], vec![0], vec![1]], vec![0, 2]);
    let mut seed = 314159u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 16) as usize
    };
    for n in 1..=20 {
        let rows = (0..n).map(|_| (0..next()%5).map(|_| next()%n).collect()).collect();
        emit(rows, (0..next()%9).map(|_| next()%n).collect());
    }
    lo_dispatch_more(&mut file);
}

fn lo_dispatch_more(file: &mut std::fs::File) {
    use std::io::Write;
    use super::{timings::Timings, Limits, ProcessorClass};
    use serde_json::json;
    let mut emit=|v:serde_json::Value| writeln!(file,"{v}").unwrap();
    for tier in Tier::EVERY {
        for (count,full) in [(0,0),(2,4),(12,130)] {
            let mut s=Selection::tiered(vec![Command::default();count],tier);
            for sub in [false,true] {
                s.full_count=full;
                if sub {s.subset=Some(Subset {units:vec![],flags:vec![]});}
                emit(json!(["text",tier as u32,sub,count,full,s.label(),s.record_directory()]));
            }
        }
        for daily in [false,true] {
            let mut u=Unit::default();
            u.daily=daily;
            emit(json!(["runs",tier as u32,daily,tier.runs(Some(&u))]));
        }
    }
    for s in ["daily","hourly","all","ALL","daily ","hourlyx","", "δ","a\n\t\""] {
        emit(json!(["parse",s,Tier::parse(s).map_or(u32::MAX,|t|t as u32)]));
    }
    for s in ["3 4","2 4","0 0","5 4","4 4","1 1 1","4","  4\n+5\t","", "42x 80",
              "4294967295 4294967295","4294967296 4294967296","2\u{2003}3"] {
        emit(json!(["processor",s,ProcessorClass::from_counts(s) as u32]));
    }
    for s in ["1",""," 1","+3","++2","0","-1","01","321","18446744073709551615","18446744073709551616"] {
        let var = "LO_DISPATCH_ORACLE_SETTING";
        std::env::set_var(var,s);
        let n=super::setting(var,||panic!()).unwrap_or(0);
        std::env::remove_var(var);
        emit(json!(["setting",s,n]));
    }
    emit(json!(["worker","seeded query failure",super::worker_count(Err(std::io::Error::other("seeded query failure"))).unwrap_err(),super::one_browser()]));
    for reason in ["","interrupted","interrupted: controlled cancellation","interrupte",
                   "missing requirements:","missing requirements: true","missing requirements",
                   "budget-exceeded:","budget-exceeded: wait","budget-exceeded","other"] {
        let mut c=Command::default();
        super::record_error(&mut c,reason.to_owned());
        let tag=["not_started","passed","failed","timed-out","skipped","interrupted"].iter().position(|&s|s==c.status).unwrap();
        let timeout=matches!(super::PhaseError::from(reason),super::PhaseError::TimedOut(..));
        emit(json!(["error",reason,tag,if timeout {3} else {tag}]));
    }
    for (wall,build,measured) in [(1200.0,1000.0,true),(0.1,0.1,true),(2.0,2.0,false),
        (6000.0,7000.0,false),(900.0000000002,1350.0,true),(40000.123456789,86400.0,true),
        (1024.000244140625,2048.000732421875,true),(2200.0,2200.0,true)] {
        let evidence=if measured {"measured"} else {"apportioned"};
        let reading=json!({"command":"true","seconds":wall,"build_seconds":build,"evidence":evidence}).to_string();
        let recorded=Timings::parse(&reading,||{}).unwrap();
        let row=Command{command:"true".into(),..Default::default()};
        for (declared,publisher,apple) in [(0.0,false,false),(1000.0,true,true),(1750.0,false,true),(1e8,true,false)] {
            let mut u=Unit::default();
            u.hourly_seconds=Some(declared);
            if publisher {u.publishes=Some("cache".into());}
            if apple {u.exclusive.push("build:apple-catalogue".into());}
            let l=Limits::for_row(&row,Some(&u),&recorded);
            let t=recorded.get(("true",None)).unwrap();
            emit(json!(["limits",declared,t.seconds,t.build_seconds,measured,publisher,apple,l.prepare.as_nanos() as u64,l.run.as_nanos() as u64]));
        }
    }
    for id in ["defects-android","defects-web-safari","defects-web-firefox","defects-web-chrome","defects-iphone","defects-ios-simulator","defects-ios","web-safari","defects-abcdef","defects-","defects-abcdefghijk"] {
        emit(json!(["wrapper",id,id.strip_prefix("defects-").is_some_and(|p|super::defects::PLATFORMS.contains(&p))]));
    }
    let repo=crate::tests::Repo::new();
    repo.write_units(include_str!("dispatch_rows.txt"));
    let mut units=Units::load(repo.directory.path(),None).unwrap();
    for variant in 0..3 {
        if variant==1 {
            for i in [0,2,3,5] {units.units[i].check="cargo fmt --all -- --check".into();}
            units.units[2].daily=true;
            units.units[5].requires.push("tool".into());
        }
        if variant==2 {
            units.units[0].platform=None;
            units.units[0].publishes=Some("product".into());
            units.units[2].prebuilt.push("product".into());
            units.units[1].prepare=Some("warm".into());
        }
        let (w,mut text)=catalog(&units);
        let mut titles:Vec<_>=super::WORKSPACE.iter().map(|s|put(&mut text,s)).collect();
        titles.extend(units.units.iter().map(|u|put(&mut text,&crate::gate::text(u))));
        for platform in [Platform::Linux,Platform::Macos] {
            for tier in Tier::EVERY {
                let commands=super::commands_in(&units,platform,tier);
                let result:Vec<_>=commands.iter().map(|c|(&c.command,&c.units)).collect();
                emit(json!(["commands",w,std::str::from_utf8(&text).unwrap(),titles,platform as u32,tier as u32,result]));
            }
        }
    }
    drop(emit);
    lo_dispatch_requests(file,&units);
}

fn lo_dispatch_requests(file:&mut std::fs::File,units:&Units) {
    use serde_json::json;
    use std::io::Write;
    for (host,tier,requests) in [
        (Platform::Linux,Tier::Hourly,vec!["row-005,row-000,row-005","row-004"]),
        (Platform::Linux,Tier::Hourly,vec!["row-002,row-001,missing-a,row-001,missing-b"]),
        (Platform::Linux,Tier::Hourly,vec!["a-,a,,a-,a","x"]),
        (Platform::Linux,Tier::Daily,vec!["row-005"]),
        (Platform::Macos,Tier::All,vec!["row-001,row-002"]),
        (Platform::Macos,Tier::All,vec!["row-000,row-004"]),
        (Platform::Macos,Tier::Daily,vec!["row-002"]),
        (Platform::Macos,Tier::Hourly,vec!["row-002"]),
        (Platform::Macos,Tier::Hourly,vec![]),
    ] {
        let only:Vec<String>=requests.into_iter().map(String::from).collect();
        let cmds=super::commands_in(units,host,tier);
        let (w,mut text)=catalog(units);
        let shell:Vec<_>=units.units.iter().map(|u|u.workspaces.shell_prepare.is_some() as u8).collect();
        let pos:Vec<_>=units.units.iter().map(|u|cmds.iter().rposition(|c|c.units.contains(&u.id)).map_or(u32::MAX,|i|i as u32)).collect();
        let names:Vec<_>=only.iter().map(|s|put(&mut text,s)).collect();
        let result=Selection::tiered(cmds,tier).select(units,host,&only);
        let answer=match result {
            Ok(sel)=>match sel.subset {
                Some(s)=>json!([s.units,s.flags,s.record_stem("HEAD")]),
                None=>json!([[],[],null]),
            },
            Err(e)=>json!(e),
        };
        writeln!(file,"{}",json!(["select",w,String::from_utf8(text).unwrap(),pos,shell,names,host as u32,tier as u32,answer])).unwrap();
    }
}
