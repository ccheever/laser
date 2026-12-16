#![allow(dead_code)]
use regex::Regex;
use std::collections::{BTreeMap,BTreeSet};
use std::path::{Component,Path,PathBuf};
#[path="substitutes.rs"]
mod substitutes;
mod k {include!("checks.rs");}
include!("original.rs");

#[derive(Default)]
struct CheckReport(Vec<u32>);
impl CheckReport {
    fn finding(&mut self,_:&str,line:usize,_:&str,_:&str) {
        self.0.push(line as u32);
    }
}
fn view(s:&str, word:u64)->&str {
    let start=(word>>32) as usize;
    &s[start..start+word as u32 as usize]
}
fn main() {
    let include=original_regex();
    let [host,legal,trailer,author]=privacy_regex();
    let pieces=["10.0.0.1","172.16.50.10","192.168.255.255","0","-","K","ſ","X","_","x.corp","a.lan","a.ts.net","a.local","a.internal","10.0.0.00","10.0.0.256","172.15.0.0","23","..."," ",": ","\t","Co-Authored-By: ","Copyright","Licensed under","//","<!--","*","/*","a","1","-","<a@b>", "x ", "x-y: a", "é","-X","(c)","", "🦀","\r"];
    let mut seed=0x1f0c3100u32;
    let mut pick=|n:usize|{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed>>8) as usize%n
    };
    let tokens=["","_","A","é","🦀","=",".",":","..","/"," ","\t","\r\n","\n","\0","a","9","@exact/", "AgentAgeRange","AgentCalendar","AgentLibrary","AgentClip","AAgentStore","@exact/bb","x","z","AgentContacts","AgentAttestation","AgentStore","\u{200d}","\u{301}","β","\u{2003}","-","abc"];
    let roots=["engine/","web/","host/","painted/","apple/","session/","app/","host",""];
    let extensions=["txt","rs","ts","md","Swift","wav","png","JPEG","css","go","tsx","a","xml","tar.gz","cpp","swift","json","contract",""];
    let mut report=CheckReport::default();
    let mut done=0;
    let mut keys=BTreeMap::new();
    let mut rows=[0;130];
    let mut arena=[0;8192];
    for i in 0..1_000_000 {
        let mut text=String::new();
        if i%23==1 {text.push_str("#!");}
        for _ in 0..pick(12) {text.push_str(tokens[pick(tokens.len())]);}
        let name=format!("{}input.{}",roots[pick(roots.len())],extensions[pick(extensions.len())]);
        if i%64==0 {
            keys.clear();
            rows[0]=0;
            rows[1]=0;
        }
        let n=keys.len();
        let slot=*keys.entry(text.clone()).or_insert(n);
        assert_eq!(k::lo_checks_insert(&mut rows,&mut arena,text.as_bytes()).unwrap(),slot as u64);
        assert_eq!(k::lo_checks_find(&rows,&arena,text.as_bytes()).unwrap(),slot as u64);
        assert_eq!(rows[0],keys.len() as u64);
        if i%64==63 {
            for ((key,&id),pair) in keys.iter().zip(rows[2..].chunks_exact(2)) {
                assert_eq!(view(std::str::from_utf8(&arena[..rows[1] as usize]).unwrap(),pair[0]),key);
                assert_eq!(pair[1],id as u64);
            }
        }
        let mut lines=[0;64];
        report.0.clear();
        substitutes::scan(&name,&text,&mut report);
        let n=k::lo_checks_substitutes(name.as_bytes(),text.as_bytes(),&mut lines).unwrap();
        assert_eq!(n,report.0.len() as i64,"{i} {name:?} {text:?}");
        assert_eq!(&lines[..n as usize],report.0,"{i} {name:?} {text:?}");
        let mut raw=text.as_bytes().to_vec();
        raw.push(i as u8);
        let flags=k::lo_checks_inspect(name.as_bytes(),&raw).unwrap();
        assert_eq!(flags&1!=0,is_source(&name,&raw),"{i} {name:?} {raw:?}");
        assert_eq!(flags&2!=0,is_binary(&name),"{i} {name:?}");
        assert_eq!(flags&4!=0,is_text(&name),"{i} {name:?}");
        if std::str::from_utf8(&raw).is_err() {
            assert_eq!(k::lo_checks_substitutes(name.as_bytes(),&raw,&mut lines).unwrap(),-1,"{raw:?}");
        }
        let suffixes=[".example.org.",".example.com",".example.net","test","invalid","localhost","example","..",""];
        let value=format!("{}{}",text,suffixes[pick(suffixes.len())]);
        assert_eq!(reserved(&value),k::lo_checks_reserved(value.as_bytes()).unwrap(),"{value:?}");
        let mut digest=[b'9';65];
        digest[pick(65)]=i as u8;
        if let Ok(s)=std::str::from_utf8(&digest[..63+pick(3)]) {
            assert_eq!(k::lo_checks_digest(s.as_bytes()).unwrap(),is_digest(s),"{s:?}");
        } else {
            assert!(!k::lo_checks_digest(&digest[..64]).unwrap() || digest[64]>127);
        }
        let mut words=[0;128];
        let mut dst=[0;1024];
        let mut path=String::new();
        for _ in 0..pick(12) {path.push_str(tokens[pick(17)]);path.push('/');}
        path.push_str(&text);
        let got=k::lo_checks_target(b"a.rs",b"lib",path.as_bytes(),1,&mut dst).unwrap();
        let expected=normalize(Path::new(&path));
        assert_eq!((got>=0).then(||std::str::from_utf8(&dst[..got as usize]).unwrap()),expected.as_deref(),"{i} {path:?}");
        let valid=!path.is_empty() && Path::new(&path).components().all(|p|matches!(p,Component::Normal(_)));
        assert_eq!(k::lo_checks_exemption_path(path.as_bytes()).unwrap(),valid,"{i} {path:?}");
        let line=pick(6);
        let span=k::lo_checks_line(text.as_bytes(),line as u64).unwrap();
        assert_eq!((span!=u64::MAX).then(||view(&text,span)),text.lines().nth(line.saturating_sub(1)),"{text:?}");
        let expr=match pick(5) {
            0=>format!("include_str!(r#\"{path}\"#)"),
            1=>format!("include_bytes!\n ( \"{path}\")"),
            2=>format!("include!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"{path}\"))"),
            3=>format!("# [ path = \"{path}\" ]"),
            _=>format!("include! {text} (\"{path}\""),
        };
        let expr=format!("{text}{expr}#[path=\"x\"]");
        let got=k::lo_checks_includes(expr.as_bytes(),&mut words).unwrap();
        let mut count=0;
        for c in include.captures_iter(&expr) {
            let l=1+expr[..c.get(0).unwrap().start()].matches('\n').count();
            let v=c.get(1).or(c.get(2)).or(c.get(3)).unwrap();
            assert_eq!(&words[3*count..3*count+3],&[l as u64,if c.get(3).is_some(){2}else{1},((v.start() as u64)<<32)|v.len() as u64],"{i} {expr:?}");
            count+=1;
        }
        assert_eq!(got,count as i64,"{i} {expr:?}");
        let num=pick(18);
        let new=if i%8==0 {text.clone()} else {num.to_string()};
        let diff=format!("diff --git a/x b/x\n+++ b/{name}\t\n@@ -{num},{} +{new},1 @@\n+{text}\n",pick(9));
        let n=k::lo_checks_additions(diff.as_bytes(),&mut words).unwrap();
        match additions(&diff) {
            Ok(added)=>{
                let mut index=0;
                for (file,lines) in added {
                    for (line,value) in lines {
                        let w=&words[index*3..];
                        assert_eq!((view(&diff,w[0]),w[1],view(&diff,w[2])),(file,line as u64,value),"{i} {diff:?}");
                        index+=1;
                    }
                }
                assert_eq!(n,index as i64,"{i} {diff:?}");
            }
            Err(e)=>assert_eq!(n,if e=="invalid added-line hunk"{-1}else{-2},"{i} {diff:?}"),
        }
        let changed=unified_old_lines(&diff);
        let added=[1,2,4,6,7,8,10,12,15,17,18,22];
        let mut hits=[0;12];
        let n=k::lo_checks_format(true,diff.as_bytes(),&added,&mut hits).unwrap();
        let mut cnt=0;
        for (j,v) in added.iter().enumerate(){
            let line=*v as usize;
            let want=changed.contains(&line)&&!(added.contains(&(*v-1))&&changed.contains(&(line-1)));
            assert_eq!(want,hits[j]!=0,"{i} {diff:?} {line}");
            cnt+=i64::from(want);
        }
        assert_eq!(n,cnt,"{i} {diff:?}");
        let mut line=String::new();
        for _ in 0..pick(10) {line.push_str(pieces[pick(pieces.len())]);}
        let flags=u32::from(host.is_match(&line)) + 2*u32::from(legal.is_match(&line)) +
                  4*u32::from(trailer.is_match(&line)) + 8*u32::from(line.trim().is_empty());
        assert_eq!(k::lo_checks_privacy(line.as_bytes(),&mut dst).unwrap(),flags,"{i} {line:?}");
        let end=author.find(&line).map_or(0,|m|m.end() as u32);
        assert_eq!(k::lo_checks_author(line.as_bytes()).unwrap(),end,"{i} {line:?}");
        done+=1;
    }
    println!("{done}");
}
