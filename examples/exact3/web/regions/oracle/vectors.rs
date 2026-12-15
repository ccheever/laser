fn hex(s: &str) -> String {
    s.bytes().map(|b|format!("{b:02x}")).collect()
}

fn main() {
    let markers = ["/*region.data*/","/*region.source*/","/*region.kernel*/",
                   "/*region.redirects*/","/*region.hints*/"];
    let author = TESTS.split("let author_text = \"").nth(1).unwrap().split('"').next().unwrap();
    let mut seed = 88431u32;
    for redirects in [true,false] {
        for row in [None,Some("0"),Some("")] {
            let mut slots = vec![markers[0],markers[2]];
            if row.is_some() { slots.insert(if redirects {1} else {2},markers[1]); }
            if redirects { slots.extend(&markers[3..]); }
            let src=slots.join("π");
            let mut cases=vec![src.clone(),slots.concat()];
            for slot in &slots {
                cases.push(src.replace(slot,""));
                cases.push(src.replace(slot,&slot.repeat(2)));
            }
            for _ in 0..8 {
                seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                slots.swap(0,(seed as usize)%src.matches("/*").count());
                cases.push(slots.join(" "));
            }
            for (i,s) in cases.iter().enumerate() {
                let hints=if i%2==0 {""} else {"h"};
                let result=loader_from(s,"/kernel.js",author,hints,row,redirects);
                let (detail,text)=match result {
                    Ok(v)=>(0,v),
                    Err(e)=>(1+markers.iter().position(|m| e==format!("Region loader needs one {m} slot in order")).unwrap(),String::new())
                };
                println!("loader\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",hex(s),hex(author),hex(hints),hex(row.unwrap_or("")),row.is_some(),redirects,detail,hex(&text));
            }
        }
    }
    for (s,row,redirects) in [
        ("/*region.data*/*region.kernel*/*region.kernel*/",None,false),
        ("/*region.data*/*region.kernel*/*region.kernel*/",None,true),
        ("/*region.data*//*region.kernel*/*region.source*/*region.source*/",Some("S"),false),
        ("/*region.data*//*region.kernel*/*region.kernel*/",None,false),
    ] {
        let (detail,text)=match loader_from(s,"K","D","",row,redirects) {
            Ok(v)=>(0,v),
            Err(e)=>(1+markers.iter().position(|m| e==format!("Region loader needs one {m} slot in order")).unwrap(),String::new())
        };
        println!("overlap\t{}\t{}\t\t{}\t{}\t{}\t{}\t{}",hex(s),hex("D"),hex(row.unwrap_or("")),row.is_some(),redirects,detail,hex(&text));
    }
}
