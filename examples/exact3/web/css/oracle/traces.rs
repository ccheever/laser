use std::collections::{BTreeMap,BTreeSet};
use serde_json::json;
fn row(data:serde_json::Value){println!("{data}")}
fn main(){
    for (tag,s) in [(b'H',""),(b'J',""),(b'P',""),(b'Q',""),(b'H',"<&\"'>"),(b'J',"</script>\u{2028}-->\u{2029}"),(b'P',"revert-layer"),(b'Q',"\x1d")]{
        let mut sheet=Sheet::default();
        let want=match tag{b'H'=>sheet.html_attr(s),b'J'=>sheet.js_attr(s,None),b'P'=>sheet.html_prefix_attr(s),_=>sheet.js_prefix_attr(s,None)};
        row(json!(["attr",tag,s,want]));
    }
    for parts in [
        vec!["\r\"\\ud83d\\ude00\\\\\\r\" "],vec!["\r\"a\"\r","\"b\""],vec!["\u{b}\"a\"","\"b\"\u{c}"],
        vec![],vec!["\"\""],vec!["\"a\"","\"b\"","expr","\"c\"","\"d\""],
        vec!["\"\\uD83D\\uDE00\"","\"\\uD83D\"","\"\\u0000\"","\"\\n\""],
        vec![" \"</script>\" ","\"-->\"","\"\\u2028\"","\"\\u2029\""],
        vec!["\"a\" trailing","'x'","null","2","\"\\t\"","\"\\\\\"","\"\\\"\""],
        vec!["\"x\"","\"\"","", "\"\"", "\"y\""],
    ]{
        let actual=fold_js_style_parts(parts.iter().map(|s|s.to_string()).collect());
        row(json!(["fold",parts,actual]));
    }
    for size in [10,11,13,14] {
        let mut sheet=Sheet::default();
        sheet.enabled=true;
        let mut css=String::new();
        for i in (0..36).rev() {
            let key=format!("k{i:02}:xxxxxxxxxxx;");
            for _ in 0..2 { sheet.html_attr(&key); }
            css.push_str(&key);
        }
        let last="z".repeat(size);
        for _ in 0..2 {sheet.html_attr(&last);}
        sheet.finalize();
        row(json!(["rank",css,last,sheet.rules_css(&(0..37).collect()),sheet.html_attr(&last)]));
    }
    for size in [1, 7, 8, 9, 39, 40, 41, 65] {
        let mut sheet=Sheet::default();
        sheet.enabled=true;
        let mut head=String::new();
        sheet.apply_doc(&mut head,false,false,false,false);
        let css="x".repeat(size);
        let h=sheet.html_attr(&css);
        let j=sheet.js_attr(&css,None);
        let snapshot=sheet.snapshot_uses();
        let p=sheet.html_prefix_attr(&css);
        let q=sheet.js_prefix_attr(&css,None);
        let delta=sheet.diff_uses(&snapshot);
        sheet.next_doc();
        sheet.replay_uses(&delta);
        let charges=sheet.snapshot_uses();
        let source=format!("{head}{h}/{j}");
        let start=head.len()+h.len()+1;
        let mut files=BTreeMap::from([("one".into(),source.as_bytes().to_vec())]);
        let mut act=BTreeMap::from([("one".into(),start..source.len())]);
        sheet.finalize_files(&mut files,&mut BTreeMap::new(),&mut act);
        let rendered=String::from_utf8(files.remove("one").unwrap()).unwrap();
        let final_attrs=[sheet.html_attr(&css),sheet.js_attr(&css,None),sheet.html_prefix_attr(&css),sheet.js_prefix_attr(&css,None)];
        row(json!(["trace",css,[h,j,p,q],snapshot,delta,charges,source,start,rendered,act["one"].start,act["one"].end,final_attrs]));
    }
    let mut sheet=Sheet::default();
    sheet.enabled=true;
    let mut tokens=String::new();
    for s in ["color:red;","color:blu;","box-shadow:<&'\";"]{
        for _ in 0..5 {tokens.push_str(&sheet.html_attr(s));}
    }
    sheet.finalize();
    for text in [tokens.as_str(),"\x1dH+1\x1d\x1dJ02\x1d\x1dP0\x1d\x1dQ2\x1d",
                 "\x1dH1x\x1d\x1dH\x1d\x1d\x1d\x1dλ\x1d\x1dJ999999999999999999999\x1d\x1dtail",
                 "text\x1dJ2\x1d\x1dQ2\x1d\x1dP2\x1d\x1dH2\x1d"]{
        for allowed in [BTreeSet::new(),BTreeSet::from([0,1,2])]{
            let mut used=BTreeSet::new();
            let output=sheet.resolve(text,&allowed,&mut used);
            let pairs:String=sheet.rules_pairs(&used).into_iter().map(|(n,b)|format!("{n}:{}:{b}",b.len())).collect();
            row(json!(["resolve",text,!allowed.is_empty(),output,used,sheet.rules_css(&used),pairs]));
        }
    }
}
