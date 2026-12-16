// Include the actual map conversions on the K side. Both arms start with
// an owned map and finish with the same BTreeMap, compared outside timing.
include!(env!("BINDINGS"));
include!(env!("FILE_MAP"));
use host::Files;
use std::time::Instant;

fn main() {
    let docs=(0..256).map(|i|format!("{i:03}.html")).collect::<Vec<_>>();
    let page=format!("{}<script>(()=>{{f()}})();</script>Z","a".repeat(1024));
    let original=docs.iter().map(|s|(s.clone(),page.as_bytes().to_vec())).collect::<Files>();
    let markup="<script type=importmap>{}</script>";
    let boot="<script>boot()</script>";
    let region=[("chunk.js","chunk"),("r.js","runtime")];
    let mut pool=Vec::new();
    let mut span=|s:&str| {
        let start=pool.len();
        pool.extend_from_slice(s.as_bytes());
        [start as u32,s.len() as u32]
    };
    let mut edits=Vec::new();
    let mut assets=Vec::new();
    for (file,body) in region {
        assets.extend(span(file));
        assets.extend(span(body));
    }
    for doc in &docs {
        edits.extend(span(doc));
        edits.extend([1024,page.len() as u32-1]);
        edits.extend(span(markup));
        edits.extend(span(boot));
    }
    let measure=|k:bool| {
        let mut files=original.clone();
        let start=Instant::now();
        if k {
            let flat=host::flat(&files);
            let mut dst=vec![0;flat.len()+pool.len()+64];
            let n=ffi::web_split_files(&flat,&pool,&edits,&assets,&mut dst).unwrap();
            files=host::unflat(&dst[..usize::try_from(n).unwrap()]);
        } else {
            let mut more=region.iter().map(|(file,s)|(file.to_string(),s.as_bytes().to_vec())).collect::<Files>();
            for doc in &docs {
                files.get_mut(doc).unwrap().splice(1024..page.len()-1,markup.bytes().chain(boot.bytes()));
            }
            files.append(&mut more);
        }
        (files,start.elapsed().as_nanos())
    };
    for i in 0..8 {
        let ((a,t),(b,u))=if i%2==0 {(measure(false),measure(true))} else {
            let k=measure(true); (measure(false),k)
        };
        assert_eq!(a,b);
        if i>0 {println!("{} {} {t} {u}",docs.len(),host::flat(&a).len());}
    }
}
