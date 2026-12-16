// Exercise the production ABI and the original private readers on the
// same generated rows. Keep formatting of private Rust errors in the oracle.
use std::collections::BTreeMap;
mod k { include!("abi/access.rs"); }
include!("readers.rs");

fn post_code(value: Result<(),String>) -> u32 {
    let Err(message) = value else {return 0};
    if message.starts_with("expected status transition") {return 1}
    if message.starts_with("status receipts preceded") {return 2}
    let phase=message.split_once(" posted ").unwrap().0;
    11+u32::try_from("initial mount unrelated change remove conceal hidden-mount hidden-change reveal"
        .split_whitespace().position(|s|s==phase).unwrap()).unwrap()
}
fn work_code(value: Result<usize,String>) -> (u32,Vec<u64>) {
    let message=match value {Ok(n)=>return (0,vec![n as u64]),Err(m)=>m};
    let numbers=||message.split(|c:char|!c.is_ascii_digit()).filter(|n|!n.is_empty())
        .map(|n|n.parse::<u64>().unwrap()).collect::<Vec<_>>();
    if message.starts_with("invalid digit") {return (1,vec![])}
    if message.starts_with("number too large") {return (2,vec![])}
    if message.starts_with("expected five") {return (3,vec![])}
    if message.starts_with("candidate work for") {return (6,numbers())}
    if message.starts_with("candidate work ") {return (4,numbers())}
    if message.starts_with("expected a cold") {return (5,numbers())}
    panic!("{message}");
}

fn main() {
    let mut state=1267183u64;
    let mut next=|| {
        state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state>>32) as usize
    };
    let keys=["a","a-1","🚪","𝚤","", "\0", "two words","=","甲","é"];
    let spaces=[""," ","\t","\r","\u{3000}","\u{a0}","\u{85}","\u{200b}"];
    let numbers=["","+","0","1","-1","++1","00","+31","18446744073709551615",
                 "18446744073709551616","2=3","٣","00\n","(2)", "2\0"];
    let posts=["phase mount","phase ","phase unrelated","phase initial",
               "post First status","post Second status","post ","post 𝚤\0", "phase reveal",""];
    let mut count=0;
    let original=original_rows();
    let anchor=DEDUP_SEED_ANCHOR;
    let mut scratch=[0;1024];
    let mut malformed=0;
    for i in 0..1_000_000 {
        let key=keys[next()%keys.len()];
        let pad=spaces[next()%spaces.len()];
        let number=numbers[next()%numbers.len()];
        let mut output=format!("{pad}DUPLICATE_AUTOMATION_VISITS: {key}={pad}{number}{pad}");
        for _ in 0..next()%4 {
            let name=if next()%2==0 {key} else {keys[next()%keys.len()]};
            output.push_str(&format!(",{pad}{name}{pad}={}",numbers[next()%numbers.len()]));
        }
        if next()%2==0 {output.push_str(" (root=2)\nDUPLICATE_AUTOMATION_VISITS:a=31")}
        let mut dst=[0;3];
        let found=k::at_access_visits(output.as_bytes(),key.as_bytes(),&mut dst).unwrap();
        let expected=parse_duplicate_counts(&output).get(key).map(|&n|n as u64);
        assert_eq!(found,u32::from(expected.is_some()),"{i} {output:?} {key:?}");
        assert_eq!((found==1).then_some(dst[0]),expected,"{i} {output:?} {key:?}");
        let mut rows=original.clone();
        let slot=next()%rows.len();
        let change=format!("work {} {pad}{} 1 0 {}",next()%12,next()%5,next()%7);
        let other=format!("work {number} 0 1 0 1");
        match next()%5 {
            0=>rows[slot]=posts[next()%posts.len()],
            1=>rows[slot]=&other,
            2=>{rows.remove(slot);},
            3=>rows.insert(slot,&change),
            _=>rows[slot]=&change,
        }
        let mut log=Vec::new();
        for s in &rows {
            log.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
            log.extend(s.as_bytes());
        }
        let posted=k::at_access_posts(&log).unwrap();
        assert_eq!(posted,post_code(status_posts(&rows)),"{i} {rows:?}");
        let work=k::at_access_work(&log,false,&mut dst).unwrap();
        let (code,words)=work_code(status_law(&rows));
        assert_eq!(work,code,"{i} {rows:?}");
        assert_eq!(dst[..words.len()],words,"{i} {rows:?}");
        let fixture=format!("{key}{pad}{number}{i}");
        let pid=u32::try_from(next()).unwrap();
        let size=k::at_access_socket(fixture.as_bytes(),pid,&mut scratch).unwrap();
        assert_eq!(&scratch[..usize::try_from(size).unwrap()],socket(&fixture,pid).as_bytes(),"{fixture:?} {pid}");
        let partial=&anchor[..next()%anchor.len()];
        let text=match i%6 {
            0=>format!("{anchor}{pad}{fixture}{anchor}"),
            1=>format!("{fixture}{partial}"),
            2=>format!("{partial}{anchor}{fixture}"),
            3=>format!("{fixture}{anchor}{partial}"),
            4=>format!("{anchor}{fixture}\0"),
            _=>format!("{fixture}{anchor}"),
        };
        let size=k::at_access_seed(text.as_bytes(),&mut scratch).unwrap();
        if text.matches(anchor).count()==1 {
            let rust=mutated_dialogs_seed(&text);
            assert_eq!(&scratch[..usize::try_from(size).unwrap()],rust.as_bytes(),"{i} {text:?}");
        } else {
            assert_eq!(size,0,"{i} {text:?}");
            if i<6 {
                assert!(std::panic::catch_unwind(||mutated_dialogs_seed(&text)).is_err());
                assert!(std::panic::catch_unwind(||assert!(size>0,"W1 seed anchor in Dialogs.swift must match uniquely")).is_err());
            }
        }
        let mut raw=fixture.into_bytes();
        raw.push(u8::try_from(i%256).unwrap());
        if std::str::from_utf8(&raw).is_err() {
            assert_eq!(k::at_access_socket(&raw,pid,&mut scratch).unwrap(),0,"{raw:?}");
            assert_eq!(k::at_access_seed(&raw,&mut scratch).unwrap(),0,"{raw:?}");
            assert_eq!(k::at_access_visits(&raw,key.as_bytes(),&mut dst).unwrap(),2,"{raw:?}");
            let mut framed=u32::try_from(raw.len()).unwrap().to_le_bytes().to_vec();
            framed.extend_from_slice(&raw);
            assert_eq!(k::at_access_posts(&framed).unwrap(),255,"{raw:?}");
            assert_eq!(k::at_access_work(&framed,false,&mut dst).unwrap(),255,"{raw:?}");
            malformed+=1;
        }
        count+=1;
    }
    println!("COUNTS {count} {malformed}");
}
