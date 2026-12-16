// The private insertion loop, ID test and five strings come from the
// original CLI. The public rank operation comes from contract-lower.
#![allow(dead_code)]
use std::collections::BTreeMap;

struct Point {
    source_id: u32,
    line: u32,
    col: u32,
    end_col: u32,
}
struct CompileError {
    id: String,
}

include!("original.rs");

fn points(keys: &[[u32; 4]]) -> BTreeMap<(u32,u32,u32,u32),u32> {
    let rows = keys.iter().enumerate().map(|(i,&[source_id,line,col,end_col])|
        (Point { source_id, line, col, end_col }, i as u32)).collect();
    original_holes(rows)
}

const IDS: &[&str] = &["lower-header-unplaced","lower-header-nested","lower-header-routeless",
    "lower-header-no-bar","lower-navigation-key","lower-navigation-back-id","lower-screen-by-state",
    "lower-nested-button","lower-round-button-label","lower-dialog-role","lower-level-without-heading",
    "lower-role-keys","lower-scroll-grows","lower-flex-on-block","lower-width-padding",
    "lower-swipe-wiring","lower-transform-drag-ineligible","lower-row-delete-button",
    "lower-delete-row","lower-sound-undeclared","lower-symbol-tint","lower-symbol-alias",
    "lower-symbol-platform","not-a-warning","","lower-termination-bound"];

const TEXTS: &[&str] = &[" blank on web too"," ships web (x), where it is blank",
    " ships web (x) and linux (y), where it is blank"," ships x, where it is blank",
    " blank on web too ships web (x) and linux (y), where it is blank","日本語 🧭",""];

#[cfg(not(generated))]
fn main() {
    for code in 0..5 {
        let (kind, name) = ("watch", "π–a");
        println!("entries\t[{code},{:?},{:?},{:?}]",kind.as_bytes(),name.as_bytes(),
                 original_text(code,kind,name).as_bytes());
    }
    for &id in IDS {
        for &msg in if id=="lower-symbol-platform" {TEXTS} else {&TEXTS[6..]} {
            println!("ranking\t[{:?},{:?},{}]",id.as_bytes(),msg.as_bytes(),
                     contract_lower::warning_rank::rank(id,msg));
        }
    }
    for keys in [
        vec![[0,2,1,1],[0,1,1,1],[0,2,1,1],[0,1,1,2]],
        vec![[u32::MAX,1,1,0],[1,1,1,0],[1,1,0,2],[1,1,0,2],[0,2,1,0]],
        vec![[0,0,0,0]],
    ] {
        println!("holes\t[{keys:?},{:?}]",points(&keys).values().collect::<Vec<_>>());
    }
    for n in [1,2,8,23] {
        for first in 0..2 {
            let all = (0..n).collect::<Vec<_>>();
            let errors = if first==1 {vec![original_first(all)]} else {all};
            println!("reply\t[{n},{first},{}]",errors.len());
        }
    }
}

#[cfg(generated)]
fn main() {
    use cli_k::{holes, entries, ranking, reply, placement, lowered};
    let count: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed = 153u64;
    let mut next = || {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed>>32) as u32
    };
    let mut done=[0usize;8];
    for i in 0..count {
        let n=(next()%9) as usize;
        let mut keys=vec![];
        for _ in 0..n {
            keys.push([next()%3,next()%3,next()%2,next()%2]);
        }
        if n>1 && i%2==0 { keys[n-1]=keys[0]; }
        let expected=points(&keys);
        let columns:[Vec<_>;4]=std::array::from_fn(|j| keys.iter().map(|k|k[j]).collect());
        let [s,l,c,e]=&columns;
        let mut ids=[0;9];
        let size=holes::cli_hole_index(s,l,c,e,&mut ids).unwrap();
        assert_eq!(size,expected.len() as i64,"case {i} {keys:?}");
        assert!(expected.values().eq(ids[..expected.len()].iter()),"case {i} {keys:?}");
        let key=if n==0 || i%4==0 {[next(),next(),0,0]} else {keys[next() as usize%n]};
        let [a,b,x,y]=key;
        assert_eq!(holes::cli_hole_find(s,l,c,e,&ids[..expected.len()],a,b,x,y).unwrap(),
                   expected.get(&(a,b,x,y)).map_or(-1,|&j|i64::from(j)),"case {i} {keys:?} {key:?}");
        done[0]+=1;
        let mut id=IDS[next() as usize%IDS.len()].to_string();
        let mut msg=TEXTS[next() as usize%TEXTS.len()].to_string();
        let ch=char::from_u32(next()%0x110000).unwrap_or('\u{fffd}');
        if i%4==0 {id.push(ch);}
        if i%8==1 {id="lower-symbol-platform".into();}
        if i%8==2 {id="lower-termination-bound".into();}
        msg.push(ch);
        msg.push_str(&next().to_string());
        match i%32 {
            0 => msg.clear(),
            1 => msg.push_str("\0\n ships web (v), where it is blank"),
            2 => msg.push_str("\r\n ships web (a) and linux (b), where it is blank"),
            3 => msg.push((i as u8%32) as char),
            4 => id.clear(),
            _ => {}
        }
        if i%4096==0 {msg.push_str(&"π".repeat(1024));}
        let mut input=id.as_bytes().to_vec();
        input.extend_from_slice(msg.as_bytes());
        let mut rank=[255u8];
        assert_eq!(ranking::cli_advice_ranks(&input,&[id.len() as u32,input.len() as u32],&mut rank).unwrap(),1,"case {i} {input:?}");
        assert_eq!(rank[0],contract_lower::warning_rank::rank(&id,&msg),"case {i} {id:?} {msg:?}");
        done[1]+=1;
        let root=i%3==0;
        let marker=placement::cli_termination_warning(id.as_bytes(),root).unwrap();
        let is_bound=original_id(&CompileError{id:id.clone()});
        assert_eq!(marker,if is_bound {if root {3} else {1}} else {0},"case {i} {id:?} {root}");
        done[2]+=1;
        let code=next()%5;
        let text=original_text(code,"widget",&msg);
        let mut buf=[0u8;2304];
        let written=entries::cli_entry_text(code,b"widget",msg.as_bytes(),&mut buf).unwrap();
        assert_eq!(written,text.len() as i64,"case {i} {code} {msg:?}");
        assert_eq!(&buf[..text.len()],text.as_bytes(),"case {i} {code} {msg:?}");
        // The stock functions take str. Test conversion at that boundary too.
        // Cycle through every byte, including controls and truncated scalars.
        let raw=[i as u8];
        let borrowed=std::str::from_utf8(&raw);
        let written=entries::cli_entry_text(code,b"widget",&raw,&mut buf).unwrap();
        let mut bytes=id.as_bytes().to_vec();
        bytes.push(raw[0]);
        let result=ranking::cli_advice_ranks(&bytes,&[id.len() as u32,bytes.len() as u32],&mut rank).unwrap();
        if let Ok(message)=borrowed {
            let expected=original_text(code,"widget",message);
            assert_eq!(written,expected.len() as i64,"case {i} {code} {raw:?}");
            assert_eq!(&buf[..expected.len()],expected.as_bytes(),"case {i} {code} {raw:?}");
            assert_eq!((result,rank[0]),(1,contract_lower::warning_rank::rank(&id,message)),
                       "case {i} {id:?} {raw:?}");
        } else {
            assert_eq!((written,result),(-2,-2),"case {i} {code} {id:?} {raw:?}");
        }
        done[3]+=1;
        let flags:Vec<_>=(0..=n).map(|_| (next()%4) as u8).collect();
        let errors=next()%6;
        let mut rejected=[0u32;16];
        let len=entries::cli_entry_table(&flags,errors,&mut ids,&mut rejected).unwrap();
        let failures=flags.iter().enumerate().filter_map(|(j,&f)| (f==1).then_some(j as u32))
            .chain(flags.len() as u32..flags.len() as u32+errors).collect::<Vec<_>>();
        assert_eq!(len,failures.len() as i64,"case {i} {flags:?} {errors}");
        assert_eq!(&rejected[..failures.len()],failures,"case {i} {flags:?} {errors}");
        assert!(ids[..flags.len()].iter().copied().eq(0..flags.len() as u32),"case {i} {flags:?} {errors}");
        done[4]+=1;
        let mut reply=[9;4];
        let first=next()%2;
        let count=next()%20+1;
        let all=(0..count).collect::<Vec<_>>();
        let expected=if first==1 {vec![original_first(all)]} else {all};
        assert_eq!(reply::cli_collection_reply(first,0,2,count,false,false,&mut reply).unwrap(),1,"case {i} {first} {count}");
        assert_eq!(reply[1] as usize,expected.len(),"case {i} {first} {count}");
        done[5]+=1;
        let digest=(u64::from(next())<<32)|u64::from(next());
        let mut bytes=[0;16];
        bytes[4..12].copy_from_slice(&digest.to_le_bytes());
        if i%2==0 {bytes[(next()%16) as usize]^=1;}
        let original=&bytes[..(next()%17) as usize];
        let account=next()%4==0;
        let changed=next()%4!=0;
        let want=if account || !changed {0} else if original.get(4..12)==Some(&digest.to_le_bytes()) {2} else {1};
        assert_eq!(lowered::cli_analysis_envelope(account,changed,original,digest).unwrap(),want,"case {i} {account} {changed} {original:?} {digest}");
        done[6]+=1;
        let mapped=i%3!=0;
        let warnings=i%7!=0;
        let mut other=bytes;
        if i%2==0 {other[next() as usize%16]^=1;}
        let other=&other[..if i%5==0 {next() as usize%17} else {original.len()}];
        let expected=if !warnings {0} else if !mapped {4} else if original==other {5} else {1};
        assert_eq!(placement::cli_check_termination(warnings,mapped,original,other).unwrap(),expected,"case {i} {warnings} {mapped} {original:?} {other:?}");
        done[7]+=1;
    }
    println!("{{\"holes\":{},\"rank\":{},\"warning_id\":{},\"refusal_text\":{},\"entries\":{},\"reply\":{},\"paging\":{},\"plans\":{}}}",
             done[0],done[1],done[2],done[3],done[4],done[5],done[6],done[7]);
}
