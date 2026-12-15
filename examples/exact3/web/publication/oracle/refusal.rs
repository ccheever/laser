#[cfg(compare)]
mod publication {
    include!(env!("BINDINGS"));
}

struct Finding {
    id: &'static str,
    message: &'static str,
    actual: Option<&'static str>,
    index: u32,
}

fn main() {
    let mut seed=0xd1a601u32;
    let mut next=|n:usize| {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed>>8) as usize%n
    };
    let words=["","a","a\0","A","\n","é","🌉","z","aa","ab","a\u{301}"];
    let mut total=0;
    for case in 0..if cfg!(compare) {1_000_000} else {32} {
        let mut errors=Vec::new();
        let mut rows=Vec::new();
        let mut data=Vec::new();
        for index in 0..(case%13) {
            let mut pick=|| words[next(words.len())];
            let id=if case%4==0 {pick()} else {"a"};
            let message=if case%4<=1 {pick()} else {"b"};
            let actual=match next(4) {0=>None,1=>Some(""),_=>Some(words[next(words.len())])};
            for field in [id,message,actual.unwrap_or("")] {
                data.extend_from_slice(field.as_bytes());
                rows.push(data.len() as u32);
            }
            rows.push(u32::from(actual.is_some()));
            errors.push(Finding{id,message,actual,index});
        }
        include!(env!("ORDER_BODY"));
        let expected:Vec<u32>=errors.iter().map(|e|e.index).collect();
        #[cfg(compare)] {
            let mut got=vec![u32::MAX;expected.len()];
            let mut scratch=got.clone();
            let n=publication::web_publication_order(&data,&rows,&mut got,&mut scratch).unwrap();
            assert_eq!(n,expected.len() as i64,"case {case} {data:?} {rows:?}");
            assert_eq!(got,expected,"case {case} {data:?} {rows:?}");
        }
        #[cfg(not(compare))] {
            let hex=data.iter().map(|b|format!("{b:02x}")).collect::<String>();
            println!("[\"{hex}\",{rows:?},{expected:?}]");
        }
        total+=1;
    }
    if cfg!(compare) {println!("{total}");}
}
