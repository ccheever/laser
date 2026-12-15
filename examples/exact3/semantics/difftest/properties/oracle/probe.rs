#![allow(dead_code,unused_imports)]
mod bindings {include!("abi/unit.rs");}
use bindings::ffi as dt_ffi;
mod rng;
static SKIP:std::sync::OnceLock<String>=std::sync::OnceLock::new();
fn skip(s:&str)->bool {SKIP.get().is_some_and(|x|x==s)}
fn hex(s:&str)->String{let mut out=String::from("x");for b in s.bytes(){out.push_str(&format!("{b:02x}"));}out}
fn span(line:&str,s:&str)->u64 {
    let a=s.as_ptr() as usize-line.as_ptr() as usize;
    ((a as u64)<<32)+(a+s.len()) as u64
}
fn flags(s:&stock::Step)->u32 {
    let ran=&s.ran;
    [s.config,s.omitted,s.input(),s.label.starts_with("clock +"),s.label=="land",
     ran.iter().any(|t|t.0=="handler"),matches!(ran.as_slice(),[("handler",_,"ok")]),
     ran.iter().all(|t|matches!(t.0,"then"|"queue")),s.lines.first().is_some_and(|l|l.starts_with("== "))]
        .into_iter().enumerate().fold(0,|m,(i,b)|m|((b as u32)<<i))
}
fn check(group:&[Vec<String>],print:bool) {
    let a:Vec<_>=group.iter().map(|s|stock::Step::new(s)).collect();
    let b:Vec<_>=group.iter().map(|s|adapt::Step::new(s)).collect();
    let mut frames=stock::Frames::default();
    let mut actual=adapt::Frames::default();
    frames.run(&a); actual.run(&b);
    assert_eq!(frames.0,actual.0,"{group:?}");
    for (i,(r,k)) in a.iter().zip(&b).enumerate() {
        let prev=i.checked_sub(1);
        let rc=r.clock(prev.map(|p|&a[p]));
        assert_eq!((r.label,&r.ran,r.config,r.omitted,r.input(),rc,flags(r)),
            (k.label,&k.ran,k.config,k.omitted,k.input(),k.clock(prev.map(|p|&b[p])),k.flags),"{group:?}");
        let mut spans=Vec::new();
        for (j,line) in r.lines.iter().enumerate(){
            let action=stock::action_of(line);
            assert_eq!(action,adapt::action_of(line),"{line:?}");
            let s=stock::number(line).map(f64::to_bits);
            assert_eq!(s,adapt::number(line).map(f64::to_bits),"{line:?}");
            if print {
                let v=action.as_ref().map(|x|hex(x)).unwrap_or("-".into());
                println!("A {} {v} {}",hex(line),s.map_or("-".to_owned(),|x|x.to_string()));
                let words=stock::Step::new(std::slice::from_ref(line));
                for (p,q,t) in words.ran {spans.extend([j as u64,span(line,p),span(line,q),span(line,t)]);}
            }
        }
        if print {
            let prev_flags=prev.map_or(0,|p| flags(&a[p]));
            let next_flags=a.get(i+1).map_or(0,flags);
            let decision=frames.0.iter().find(|f| f.0==i).map_or(0,|f|if f.1.is_empty(){2}else{1});
            println!("S {prev_flags} {} {next_flags} {rc} {decision} {} | {}",flags(r),
                spans.iter().map(u64::to_string).collect::<Vec<_>>().join(" "),
                r.lines.iter().map(|l|hex(l)).collect::<Vec<_>>().join(" "));
        }
    }
}
fn main(){
    SKIP.set(std::env::args().nth(1).unwrap_or_default()).unwrap();
    let lines=|s:&str|s.split('\n').map(str::to_string).collect::<Vec<_>>();
    let boot=lines("== boot\nslot a 0");
    let input=lines("== tap x\nran handler a ok\nview ");
    let land=lines("== land\nran then go ok\nran queue a refused\ncommand x");
    let clock=lines("== clock +0\nderive v 0");
    check(&[boot.clone(),input.clone(),land.clone(),clock.clone(),land.clone(),lines("n3ff0000000000000")],true);
    let vocabulary=["", "== boot","== type a","== tap ","== land","== clock +","== clock","== land ","== ","==tap","slot ","slot","derive ","resource ","command ","view ","ran handler ok","ran handler a ok","ran handler x refused","ran handler a ok now","ran then t refused","ran queue x ok","ran task x ok","ran ","ran a b","ran a","ran  a  b ç\t🙂","ran \tA\u{2002}β\u{a0}ok","ran handlerz a ok","ran","n+00000000000000a","n0123456789abcdef","nzzzzzzzzzzzzzzzz",observe::OMITTED_COMMIT];
    for s in vocabulary {
        let mut middle=input.clone();
        middle.push(s.to_string());
        check(&[boot.clone(),middle,land.clone()],true);
        check(&[boot.clone(),vec![s.into(),"slot ".into()],land.clone()],true);
        let mut after=land.clone();
        after.push(s.to_string());
        check(&[boot.clone(),input.clone(),after],true);
    }
    check(&[vec![],input.clone(),vec![],clock.clone()],true);
    check(&[boot.clone(),lines("== tap a\nran handler x ok"),land.clone()],true);
    check(&[boot.clone(),input.clone(),lines("== land")],true);
    check(&[boot.clone(),input.clone()],true);
    let mut r=rng::Rng::new(1090);
    let mut total=0usize;
    for i in 0..350000 {
        let mut group=Vec::new();
        for j in 0..3 {
            let mut s=vec![vocabulary[r.below(10) as usize].to_string()];
            for _ in 0..r.below(5) {s.push(r.pick(&vocabulary).to_string());}
            if i%2==0 {s.push(format!("ran {}\u{2003}{} {}",r.pick(&vocabulary),r.next_u64(),r.pick(&vocabulary)));}
            s.push(format!("n{:016x}",r.next_u64()));
            group.push(s);
        }
        check(&group,false);
        total+=group.len();
    }
    println!("COUNT {total}");
}
