#![allow(dead_code,unused_imports)]
use std::path::{Path,PathBuf};
extern crate self as contract_difftest;
mod bindings {include!("abi/unit.rs");}
use bindings::ffi as dt_ffi;
mod rng;
use rng::Rng;
static SKIP:std::sync::OnceLock<String>=std::sync::OnceLock::new();
fn skip(name:&str)->bool {SKIP.get().is_some_and(|x|x==name)}
fn text(s:&str)->String{let mut out=String::from("x");for b in s.bytes(){out.push_str(&format!("{b:02x}"));}out}
fn present(path:&Path)->bool{!path.to_string_lossy().contains("missing")}
mod leanrun {
    pub fn project()->std::path::PathBuf { "semantics".into() }
}

fn narrow_count(i:usize,r:&mut Rng) {
    use std::num::IntErrorKind;
    let edges=["+","","+0004294967296x","4294967295x","4294967296","4294967295","0","0x1","-1"];
    let token=if i<edges.len(){edges[i].into()}else{
        let number=match i%3 {
            0=>r.next_u64(),
            1=>r.next_u64() & 0xffff_ffff,
            _=>4294967290+r.below(16) as u64,
        };
        format!("{}{number}{}",r.pick(&["","+","00000","+0000","-"]),r.pick(&["","","","x","0","δ","\0"]))
    };
    let mut job=[1,100,50,if i%2==0{2}else{3},0];
    let col=job[3] as usize-1;
    let before=job;
    let reply=dt_ffi::dt_cli_trial(6,1,token.as_bytes(),true,&mut job).unwrap();
    match token.parse::<u32>() {
        Ok(n)=>assert_eq!((reply,job[col],job[3]),(0,n as u64,0),"{token:?}"),
        Err(e)=>{
            let code=match e.kind() {
                IntErrorKind::Empty=>4, IntErrorKind::InvalidDigit=>5, IntErrorKind::PosOverflow=>6,
                _=>unreachable!(),
            };
            assert_eq!((reply,job),(code,before),"{token:?}");
        }
    }
}

fn trial_cases(i:usize,r:&mut Rng,nums:&[&str]) {
    let fixed:&[&[&str]]=&[
        &["--bad"],&[],&["--count"],&["--batch"],&["--seed"],&["--seed",""],
        &["--count","+"],&["--seed","-1"],&["--seed","0x1"],&["--count","18446744073709551616"],
        &["--seed","18446744073709551615","--count","+8","--batch","0"],
        &["--seed","321","--seed","+001","--count","0"],&["--batch","7","--batch","52"],
        &["--count","1"],&["--count","0"],&["--count","4294967296"],
        &["--base","abc"],&["--base","--base"],&["--base","a","--base","β"],&["--base"],&["--base",""],
        &[""],&["dir","--count","0","β",""],&["dir","--seed","2","--batch","1"],
        &["+"],&["-"],&["0x1"],&["+7","ignored"],&["18446744073709551615"],&["18446744073709551616"],
        &["--seedx"],&["--countx"],&["--batchx"],&["--basex"],&["--count","0","--bad"],
        &["--count","5","--seed","--count"],&["--seed","+42","--count","7"],
    ];
    let flags=["--seed","--count","--batch","--base","--invalid","-","δ",""];
    let args:Vec<String>=if i<fixed.len() {fixed[i].iter().map(|s|s.to_string()).collect()}
    else {match i%6 {
        0=>vec!["--seed".into(),r.next_u64().to_string(),"--count".into(),r.next_u64().to_string()],
        1=>vec![r.next_u64().to_string(),format!("d{}",r.next_u64())],
        2=>vec!["--base".into(),format!("rev-{}",r.next_u64()),"--base".into(),r.pick(&flags).to_string()],
        3=>vec!["--batch".into(),format!("+{}",r.next_u64()),"--seed".into(),r.pick(nums).to_string()],
        4=>vec![r.pick(nums).to_string(),r.pick(&flags).to_string(),r.next_u64().to_string()],
        _=>(0..r.below(12)).map(|_|match r.below(4) {
            0=>r.pick(nums).to_string(),1=>r.next_u64().to_string(),_=>r.pick(&flags).to_string()
        }).collect(),
    }};
    let emit=i<fixed.len();
    let av=if emit{args.iter().map(|s|text(s)).collect::<Vec<_>>().join(" ")}else{String::new()};
    type Parse=fn(&[String])->Result<(u64,usize,usize,Vec<PathBuf>),String>;
    let routes:[(u32,Parse,Parse);6]=[
        (6,stock::random,adapt::random),(7,stock::numbers,adapt::numbers),(8,stock::arith,adapt::arith),
        (9,stock::types,adapt::types),(10,stock::lowering,adapt::lowering),(12,stock::expansion,adapt::expansion),
    ];
    for (tag,parse,adapt) in routes {
        let expected=parse(&args);
        assert_eq!(adapt(&args),expected,"{tag} {args:?}");
        if !emit {continue;}
        match expected {
            Ok((seed,count,batch,paths))=>{
                let default=paths==[Path::new("semantics/corpus")];
                let dirs=if default {String::new()}else{
                    paths.into_iter().map(|p|format!("{}\0",p.to_str().unwrap())).collect()
                };
                println!("T {tag} {} {seed} {count} {batch} {} |{av}",if default{7}else{0},text(&dirs));
            }
            Err(e)=>{
                let status=if e.starts_with("unknown argument "){2}else if e.ends_with(" needs a value"){3}
                    else if e.ends_with("cannot parse integer from empty string"){4}
                    else if e.ends_with("invalid digit found in string"){5}
                    else{assert!(e.ends_with("number too large to fit in target type"));6};
                println!("T {tag} {status} 0 0 0 x |{av}");
            }
        }
    }
    let base=stock::base(&args);
    assert_eq!(adapt::base(&args),base,"{args:?}");
    if emit {
        match base {
            Ok(value)=>println!("B 0 {} |{av}",value.as_deref().map(text).unwrap_or("-".into())),
            Err(e)=>println!("B {} - |{av}",if e=="--base needs a revision"{3}else{assert!(e.starts_with("unknown argument "));2}),
        }
    }
    let mut show=args;
    show.insert(0,"show".into());
    let seed=stock::show(&show);
    assert_eq!(adapt::show(&show),seed,"{show:?}");
    if emit {println!("S {} {} {}",text(show.get(1).map_or("",String::as_str)),seed.is_some(),seed.unwrap_or(0));}
}
fn main(){
    SKIP.set(std::env::args().nth(1).unwrap_or_default()).unwrap();
    let mut r=Rng::new(0xb764);
    let commands=["gate","corpus","explore","verify","quick","random","numbers","arith","types","lowering","lowering-corpus","expansion","show","--help","-h","","help","GATE","arith ","lowering-","gate\0","unknown","-","gáte"];
    let flags=["--confirm","--steps","--walk-seed","--walks"];
    let nums=["0","1","+","0x","0x+","0x+1","0X11","-1","18446744073709551615","18446744073709551616",
        "0xFFFFFFFFFFFFFFFF","0x10000000000000000","0x00000000000000001","0x1z","9+9"," 42","9 ","+20","δ","0x90fA",""];
    let options=["--runner-only","--types","--prove","--confirm","--walk-seed","--steps","--walks","--x","file","","-"];
    let names=["","gen-","gen-1","gen-22:x","gen-.contract:case","f.contract",":",".contract:","a.contract:x:y","a:b.contract:c","géñ-z","💡.contract:e"];
    let mut paths=vec!["runner/src/stdlib.rs","runner/src/format.rs","semantics/Contract/Format.lean",
        "semantics/corpus/properties/holds.test.contract","semantics/corpus/localized/strings/en.json",
        "semantics/corpus/localized/strings/removed.json","runner/src/runner/each.rs","semantics/corpus/.contract","semantics/corpus/a.contract",
        "semantics/corpus/.test.contract","semantics/corpus/x.test.test.contract","semantics/corpus/not.contract.bak",
        "plan/format.derived.rs","plan/view_action.TXT","contract/x/.clock","runner/each/./","runner///./","plan/","", "plan/../","plan/tx/../","plan/FOOδTimer+Str.ext","plan/other.format","semantics/corpus/","plan/view.action","plan/view.action.lean"];
    let words:Vec<&str>=AREAS.iter().flat_map(|(keys,_)|keys.iter().copied()).chain(["","other","route7","fñ","x"]).collect();
    paths.extend(words.iter().copied());
    let root=Path::new("");
    let semantics=Path::new("semantics");
    let mut narrow=Rng::new(0xae1c);
    let mut trials=Rng::new(0x82bdcc);
    let mut total=0;
    for i in 0..1000000usize {
        narrow_count(i,&mut narrow);
        trial_cases(i,&mut trials,&nums);
        let cmd=if i<commands.len(){commands[i].into()}else if i%2==0{r.pick(&commands).to_string()}else{format!("{}{}",r.pick(&commands),r.next_u64())};
        let args=vec![cmd.clone()];
        let route=stock::route(&args);
        assert_eq!(adapt::route(&args),route);
        if i<commands.len(){println!("D {} {route}",text(&cmd));}
        let mut args:Vec<String>=if i<nums.len() {
            vec!["app.contract".into(),flags[i%4].into(),nums[i].into()]
        }else if i<nums.len()+options.len(){
            vec![options[i-nums.len()].into()]
        }else if i%2==0{
            vec![format!("file{i}"),"--types".into(),"--runner-only".into(),"--walk-seed".into(),format!("0x{:x}",r.next_u64()),
                "--prove".into(),format!("M{i}"),"--prove".into(),"".into(),r.pick(&flags).to_string(),r.next_u64().to_string()]
        }else{
            (0..r.below(11)).map(|_|if r.chance(2,3){r.pick(&options).to_string()}else{r.pick(&nums).to_string()}).collect()
        };
        if i%37==35{args.clear();}
        let result=stock::verify(&args);
        assert_eq!(adapt::verify(&args),result,"{args:?}");
        if i<160 {
            let av=args.iter().map(|s|text(s)).collect::<Vec<_>>().join(" ");
            match result {
                Ok((file,o))=>println!("V {} {} {} {} {} {} {} {} |{av}",text(file.to_str().unwrap()),o.prove.as_deref().map(text).unwrap_or("-".into()),
                    o.types,o.runner_only,o.walks,o.steps,o.walk_seed.map(|n|n.to_string()).unwrap_or("-".into()),o.confirm),
                Err(s)=>{
                    let err=if s.starts_with("verify needs a file"){1}else if s.starts_with("unknown argument"){2}
                        else if s=="--prove needs a module name"{3}else if s.ends_with(" needs a number"){4}else{assert!(s.ends_with(" needs an unsigned integer"));5};
                    println!("E {err} |{av}");
                }
            }
        }
        let name=if i<names.len(){names[i].into()} else {format!("{}{}{}",r.pick(&names),r.next_u64(),r.pick(&names))};
        let rep=stock::reproduce(&name);
        assert_eq!(adapt::reproduce(&name),rep);
        if i<30 { println!("R {} {}",text(&name),text(&rep)); }
        let mut changed=Vec::new();
        let n=if i<paths.len(){1}else{r.below(5) as usize};
        for _ in 0..n {
            let f=if i<paths.len(){paths[i].into()}else{match r.below(5){
                0=>format!("semantics/corpus/{}/{}.test.contract",r.pick(&["assets","missing",""]),r.next_u64()),
                1=>r.pick(&paths).to_string(),
                _=>format!("runner/{}{}{}.rs",r.pick(&words).to_ascii_uppercase(),r.pick(&["_","δ",".","9","/",""]),r.pick(&words)),
            }};
            changed.push(f);
        }
        let watched:Vec<_>=changed.iter().collect();
        let files=stock::corpus(root,semantics,&watched).unwrap();
        assert_eq!(adapt::corpus(root,semantics,&watched).as_ref(),Ok(&files),"{changed:?}");
        if i<paths.len() {
            let mut names=String::new();
            let mut direct=String::new();
            let mut all=false;
            for p in files {
                if p==Path::new("semantics/corpus") {all=true;continue;}
                let short=p.strip_prefix("semantics/corpus").unwrap().to_str().unwrap();
                if short=="counter.contract"{continue;}
                if short.ends_with(".contract"){direct=p.to_str().unwrap().into();}
                else{names.push_str(short);names.push(';');}
            }
            println!("P {} {all} {} {}",text(&changed[0]),text(&direct),text(&names));
        }
        total+=1;
    }
    println!("COUNT {total}");
}
