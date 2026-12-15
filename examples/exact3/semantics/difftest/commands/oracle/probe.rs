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
    let mut total=0;
    for i in 0..1000000usize {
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
