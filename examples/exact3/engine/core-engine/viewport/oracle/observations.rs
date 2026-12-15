mod bridge {
    use crate as k;
    use crate::original::LayoutRetirement;
    include!("effects.rs");
    pub fn after(first:Option<LayoutRetirement>,then:Option<LayoutRetirement>)->Option<LayoutRetirement>{
        include!("retire.rs")
    }
}
fn observations() {
    use std::{cell::Cell,rc::Rc};
    for present in 0..4 {
        for answers in 0..4 {
            let trace=Rc::new(Cell::new(0));
            let poll=|slot:u32| -> Option<original::LayoutRetirement> {
                let t=trace.clone();
                (present & slot != 0).then(||Box::new(move||{
                    t.set(t.get()*10+slot);
                    answers & slot != 0
                }) as original::LayoutRetirement)
            };
            let mut queue=original::after(poll(1),poll(2));
            let mut adapted=bridge::after(poll(1),poll(2));
            for _ in 0..2 {
                let ready=queue.as_mut().map_or(2,|f|f() as u32);
                let order=trace.replace(0);
                let actual=adapted.as_mut().map_or(2,|f|f() as u32);
                assert_eq!((actual,trace.replace(0)),(ready,order));
                println!("poll\t{present}\t{answers}\t{order}\t{ready}");
            }
        }
    }
    let record=|text:&str| {
        let p=original_policy(text).map_or(3,|p|p as u32);
        println!("policy\t{text}\t{p}\t{}",original_dismissal(text));
    };
    for keyword in ["resizes-content","resizes-visual","overlays-content","on-drag",
                    "interactive","on-drag-with-accessory","interactive-with-accessory"] {
        record(keyword);
        // Keep the length fixed and change exactly one byte at every offset.
        for i in 0..keyword.len() {
            let mut other=keyword.as_bytes().to_vec();
            other[i]=if keyword=="on-drag" {b'X'} else {b'x'};
            assert_ne!(other[i],keyword.as_bytes()[i]);
            record(std::str::from_utf8(&other).unwrap());
        }
    }
    for text in ["resizes-visuaL","on-drAg",""] {record(text);}
    for field in [false,true] {
        for white in exact_schema::WhiteSpace::ALL {
            println!("white\t{field}\t{}\t{}",white as u32,original::field_white_space(field,white) as u32);
        }
    }
    for wire in [0,1,2,3,4,255] {
        println!("hyphen\t{wire}\t{}",original::paragraph_hyphens(wire) as u32);
    }
}
