// Generate canonical observations and malformed transfers separately.
// The real Rust queue predicate and qualification code are linked in scratch.
use k::ffi::*;
use serde_json::{Value,json};
use std::collections::BTreeSet;
include!("reader-oracles.inc");

fn record(counts:&mut [u32],idx:usize,case:usize,input:&[u8],expected:bool,got:bool) {
    assert_eq!(got,expected,"reader {idx} input {case}: {input:?}");
    counts[2*idx+usize::from(!got)]+=1;
}

fn corrupt(mut bytes:Vec<u8>,n:usize)->Vec<u8> {
    match n%19 {
        0=>bytes.truncate(n%bytes.len()),
        1=>bytes.push(0xff),
        2=>bytes.insert(0,0),
        3=>bytes.clear(),
        4=>bytes.splice(0..0,[b'[',b'\n']).for_each(drop),
        5=>bytes.insert(0,b'\r'),
        _=>{}
    }
    bytes
}
fn parse(bytes:&[u8])->Option<Value>{serde_json::from_slice(bytes).ok()}

pub fn readers(mut next:impl FnMut()->usize)->[u32;16] {
    let mut counts=[0u32;16];
    let snippets=["","\n","\r\n","{}","\0","editor 是 🦀","\t","\u{007f}","\\","\""];
    let full=["stage 0 text rect ","stage 0 editing rect ","stage 1 text rect ","stage 1 editing rect "];
    for i in 0..1_000_000 {
        let bits=next();
        let name=format!("{}{}",snippets[bits%snippets.len()],i);
        let seed=["control","field-drops-insets","field-placeholder"][next()%3];
        let mut fields=Vec::new();
        for (j,s) in full.iter().enumerate() {
            if bits&(1<<j)!=0 {fields.push(json!(format!("{s}{name}")));}
        }
        if bits&64!=0 {fields.push(json!([null,{"nested":[]}]));}
        let raw=corrupt(serde_json::to_vec(&fields).unwrap(),next());
        let ok=parse(&raw).and_then(|v|v.as_array().map(|a|match seed {
            "control"=>a.is_empty(),
            "field-drops-insets"=>full.iter().all(|p|a.iter().any(|x|x.as_str().is_some_and(|s|s.starts_with(p)))),
            _=>!a.is_empty()
        })).unwrap_or(false);
        record(&mut counts,0,i,&raw,ok,at_fields_traits(seed.as_bytes(),&raw).unwrap());

        let seeded=next()%2==0;
        let msg="first-read-identity: read 42 instead of scene node 17";
        let failures=match next()%5 {
            0=>json!([]),1=>json!([{"diagnostic":msg}]),2=>json!([{"diagnostic":name}]),
            3=>json!([null,null]),_=>Value::Null
        };
        let raw=corrupt(serde_json::to_vec(&json!({"fixtures":[{"name":name,"failures":failures}]})).unwrap(),next());
        let ok=parse(&raw).is_some_and(|v|v["fixtures"].as_array().is_some_and(|a|a.len()==1 &&
            a[0]["failures"].as_array().is_some_and(|f|if seeded {f.len()==1 && f[0]["diagnostic"]==msg} else {f.is_empty()})));
        record(&mut counts,1,i,&raw,ok,at_fields_identity(&raw,seeded).unwrap());

        let steps:Vec<_>=(0..bits%4).map(|j|json!({"field-turns":if j==2 && seeded {"no"} else {"yes"},"value":name})).collect();
        let raw=corrupt(serde_json::to_vec(&steps).unwrap(),next());
        let mut gates=String::new();
        for j in 0..steps.len(){gates+=&format!("test.{j}\ntest.{j}.advance\n");}
        gates+="test";
        let right=next()%5!=0;
        if !right {gates.push('!');}
        let ok=right && parse(&raw).is_some_and(|v|v.as_array().is_some_and(|a|a.iter().all(|r|r["field-turns"]=="yes")));
        record(&mut counts,2,i,&raw,ok,at_fields_checkpoint(b"test",&raw,gates.as_bytes()).unwrap());

        let backs=bits%3;
        let turns=vec![json!({"cause":{"Event":"Back"}});backs];
        let good=next()%2==0;
        let ui=json!({"name":name,"turns":turns,"checks":[],"refusal":"","presenterFailure":"","objects":[i]});
        let want=json!({"name":name,"backs":backs+usize::from(!good),"objects":[i]});
        let raw=corrupt(serde_json::to_vec(&[ui,want]).unwrap(),next());
        let ok=good && parse(&raw).is_some();
        record(&mut counts,3,i,&raw,ok,at_fields_notes_compare(&raw).unwrap());

        let cases=[json!({"name":name})];
        let rows=[json!({"name":name,"failures":failures})];
        let errors=qualify_with(&cases,&rows,&[]);
        let mut expected=errors.iter().map(|x|format!("{x}\n")).collect::<String>();
        let accepted=if seeded {errors.iter().any(|s|s.contains("enabled:"))} else {errors.is_empty()};
        let raw=corrupt(serde_json::to_vec(&json!({"cases":cases,"rows":rows,"awaited":[]})).unwrap(),next());
        if !right {expected.push('!');}
        let ok=right && parse(&raw).is_some();
        record(&mut counts,4,i,&raw,ok,at_fields_qualify(&raw,expected.as_bytes(),seeded,accepted).unwrap());

        let symbol=["ExactFieldSubmit","ExactTestIdentifiers","ExactDialogFeatures","ExactAuthoredInert",
                    "exact_clock_shown_field_edit_queued","exact_images_clock_shown_field_edit_queued",""][next()%7];
        let text=format!("{name}{symbol}");
        let ok=if seeded { !["ExactFieldSubmit","ExactTestIdentifiers","ExactDialogFeatures","ExactAuthoredInert"].iter().any(|k|text.contains(k)) }
               else { text.contains("exact_clock_shown_field_edit_queued") && !text.contains("exact_images_clock_shown_field_edit_queued") };
        record(&mut counts,5,i,text.as_bytes(),ok,at_fields_product_text(seeded,text.as_bytes()).unwrap());

        let tag=next()%SCRIPT.len();
        let line=if right {format!("{name}{}",SCRIPT[tag].1)} else {name.clone()};
        let ok=right && (tag==0)==seeded;
        let (out,err)=if tag==0 {(line.as_str(),"")}else{("",line.as_str())};
        record(&mut counts,6,i,line.as_bytes(),ok,at_fields_keyboard(u32::try_from(tag).unwrap(),seeded,out.as_bytes(),err.as_bytes()).unwrap());

        let src=format!("{name}{}{}",if bits&4==0 {GUARD}else{""},if bits&8==0 {TAKE}else{""});
        let field=format!("{}{}{}",if seeded {HELPER}else{""},if right {BODY}else{""},name);
        record(&mut counts,7,i,src.as_bytes(),queue(&src,&field),at_fields_queue(src.as_bytes(),field.as_bytes()).unwrap());
    }
    counts
}
