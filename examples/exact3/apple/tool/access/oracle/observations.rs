// Extra observers on copies in scratch. The stock and linked suites always
// use the untouched integration tests.
use exact_apple_tool::{root, Result};
use std::collections::BTreeMap;
use serde_json::json;

fn capture(scene: &exact_scene::Snapshot, debug: bool) {
    let mut rows = Vec::new();
    let work = std::cell::Cell::new([0;3]);
    for id in scene.all_reading_order() {
        let item = &scene.item(id).unwrap().node;
        if debug { assert_eq!(scene.counted_inert(id, &work), scene.inert(id)); }
        rows.push((id,item.generation,item.flags,scene.parent(id),scene.inert(id)));
    }
    println!("ACCESS {}",json!(["inert",rows,work.get()[2]]));
}

fn receipt(rows: &[&str]) {
    println!("ACCESS {}",json!(["status",rows,status_posts(rows),status_law(rows)]));
}

#[test]
fn receipts_and_seeds() {
    let rows = original_rows();
    receipt(&rows);
    for i in 0..rows.len() {
        let mut test=rows.clone();
        test.remove(i);
        receipt(&test);
    }
    for (i, change) in [(4,"work 0 0 0 0 0"),(1,"work 1 0 1 0 0"),
                        (1,"work 9 0 9 0 9"),(4,"post Second status"),
                        (1,"work 9 0 1 0"),(1,"work 0 1 1 1 1"),(1,"work 1 +0 0 0 1"),
                        (1,"work 1\u{2003}0 1\t0 1"),(1,"work 1 0 0 0 18446744073709551616"),
                        (1,"work 1 0 -2 0 1"),(1,"work 18446744073709551615 1 1 1 1")] {
        let mut test=rows.clone();
        test[i]=change;
        receipt(&test);
    }
    for extra in ["work 1 0 8 0 1","work 1 0 1 0 8","work 0 3 3 3 3","post extra","phase"] {
        let mut test=rows.clone();
        test.push(extra);
        receipt(&test);
    }
    // Keep all nine markers while changing their order or spelling.
    for (i,label) in rows.iter().enumerate() {
        if !label.starts_with("phase ") { continue; }
        let mut test=rows.clone();
        test[i]="phase ";
        receipt(&test);
        let mut extra=rows.clone();
        extra.insert(i+1,"post ");
        receipt(&extra);
    }
    let mut swapped=rows.clone();
    swapped.swap(0,2);
    receipt(&swapped);
    swapped.insert(0,"post early");
    receipt(&swapped);
    for extra in ["work ","work","work 1 1 1 1 1 1","work 1 1 1 1 1 18446744073709551616",
                  "work 1 1 1 1 1 +","work 1 0 2 0 3","post","phase "] {
        let mut test=rows.clone();
        test.push(extra);
        receipt(&test);
    }
    let mut before=vec!["post early"];
    before.extend(rows);
    receipt(&before);
    let source=std::fs::read_to_string(root().join("apple/swift/Dialogs.swift")).unwrap();
    for s in [&source[..],DEDUP_SEED_ANCHOR,&format!("🔔\n{DEDUP_SEED_ANCHOR}end")] {
        println!("ACCESS {}",json!(["seed",s,mutated_dialogs_seed(s)]));
    }
    for group in groups() {
        for count in [0,1,2] {
            let body=group.iter().map(|id|format!("{id}={count}")).collect::<Vec<_>>().join(", ");
            let output=format!("stderr\n DUPLICATE_AUTOMATION_VISITS: {body} (root=2 scene=2 modal=1)\n");
            visits(&output,group);
        }
    }
    for line in ["","DUPLICATE_AUTOMATION_VISITS: a, b, c", "DUPLICATE_AUTOMATION_VISITS: a=2,missing",
                 "DUPLICATE_AUTOMATION_VISITS: ,=1, =,a=,b=1,",
                 "DUPLICATE_AUTOMATION_VISITS: a =0 (b=9, a=2",
                 "DUPLICATE_AUTOMATION_VISITS:a=8, b=7, a= +12, a=oops",
                 "DUPLICATE_AUTOMATION_VISITS:\nDUPLICATE_AUTOMATION_VISITS:a=1",
                 "DUPLICATE_AUTOMATION_VISITS:a=1\r\nDUPLICATE_AUTOMATION_VISITS:a=4",
                 "DUPLICATE_AUTOMATION_VISITS:a=71, b=12, x=43 (a=2",
                 "DUPLICATE_AUTOMATION_VISITS:a=71, b=12, x=43 (",
                 "DUPLICATE_AUTOMATION_VISITS: (b=9, a=2",
                 "DUPLICATE_AUTOMATION_VISITS:",
                 "DUPLICATE_AUTOMATION_VISITS: a=0, a=2, a=-1, b= +5, =0, x=1=1",
                 " DUPLICATE_AUTOMATION_VISITS: a=18446744073709551615,b=18446744073709551616",
                 "DUPLICATE_AUTOMATION_VISITS: \u{3000}a\u{a0}= +3\nDUPLICATE_AUTOMATION_VISITS:a=4",
                 "bad DUPLICATE_AUTOMATION_VISITS:a=1\r\nDUPLICATE_AUTOMATION_VISITS:a=10 (ignored, b=4"] {
        visits(line,&["a","b","","x"]);
    }
}
fn visits(s:&str, keys:&[&str]) {
    let map=parse_duplicate_counts(s);
    println!("ACCESS {}",json!(["visits",s,keys,keys.iter().map(|&k|map.get(k)).collect::<Vec<_>>()]));
}
