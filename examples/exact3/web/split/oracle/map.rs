// Exercise the same Files::get_mut, Vec::splice and Files::append operations
// as data_split.rs, independently of the adapter and of the K code.
fn main() {
    use host::{Files,flat,unflat};
    fn hex(a:&[u8])->String { a.iter().map(|b|format!("{b:02x}")).collect() }
    fn words(a:&[usize])->String { a.iter().map(usize::to_string).collect::<Vec<_>>().join(",") }
    for count in [0,1,2,3] {
        let html="A<script>(()=>{f()})();</script>Z";
        let mut files=Files::from([
            ("β.html".into(),html.as_bytes().to_vec()),
            ("a.html".into(),html.as_bytes().to_vec()),
            ("z.bin".into(),vec![255,0,1]),
            ("chunk.js".into(),b"old".to_vec()),
        ]);
        let input=flat(&files);
        let mut read=files["a.html"][1..html.len()-1].to_vec();
        read.extend(&files["β.html"][html.len()-1..]);
        let mut data=String::new();
        let mut span=|s:&str| {let start=data.len(); data.push_str(s); [start,s.len()]};
        let mut edits=vec![];
        let mut scripted=false;
        let names=if count==3 {["a.html","β.html"]} else {["β.html","a.html"]};
        for (i,path) in names.into_iter().take(count).enumerate() {
            let (map,boot)=if i==0 && count!=3 {("","")} else {("map","boot")};
            let end=html.len()-1;
            edits.extend(span(path));
            edits.extend([1,end]);
            edits.extend(span(map));
            edits.extend(span(boot));
            let page=files.get_mut(path).unwrap();
            if map.is_empty() {
                let head="<script>(()=>{";
                let inline=format!("{head}const regionScript=document.currentScript;");
                page.splice(1..1+head.len(),inline.bytes());
            } else {
                page.splice(1..end,map.bytes().chain(boot.bytes()));
                scripted=true;
            }
        }
        let mut chunks=Files::new();
        let mut assets=vec![];
        for (path,value) in [("chunk.js","new"),("r.js","runtime"),("chunk.js","last")] {
            assets.extend(span(path));
            assets.extend(span(value));
            chunks.insert(path.to_owned(),value.as_bytes().to_vec());
        }
        if scripted { files.append(&mut chunks); }
        let out=flat(&files);
        assert_eq!(unflat(&out),files);
        println!("{}\t{}\t{}\t{}\t{}\t{}\t{}",hex(&input),hex(data.as_bytes()),words(&edits),words(&assets),hex(&out),html.len(),hex(&read));
    }
}
