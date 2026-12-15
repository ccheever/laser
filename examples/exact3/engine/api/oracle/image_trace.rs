// Inserted in the scratch fixture only during harvest. Mirror published
// dimensions per scope so each vector can be replayed independently.
fn trace_batch(scene: &ImageScene, scope: u64, sizes: &[ImageSize], verdict: Verdict) {
    thread_local! {
        static PREVIOUS: std::cell::RefCell<BTreeMap<u64,(u32,u32)>>=Default::default();
    }
    let size=&sizes[0];
    assert!(sizes.len()<=2 && sizes.iter().all(|x|x==size));
    let snap=scene.producer.snapshot();
    let header=snap.header;
    let generation=snap.item(size.node).map_or(0,|item|item.node.generation);
    let source=snap.row::<scene::ImageSource>(size.node).map_or("",|(_,s)|s.as_str());
    let (w,h)=PREVIOUS.with(|map| {
        let mut entries=map.borrow_mut();
        let old=entries.get(&scene.scope.0).copied().unwrap_or_default();
        if verdict==Verdict::Accepted {entries.insert(scene.scope.0,(size.width.to_bits(),size.height.to_bits()));}
        old
    });
    let hex=source.bytes().chain(size.source.bytes()).map(|v|format!("{v:02x}")).collect::<String>();
    if let Ok(path)=std::env::var("EA_LOG"){
        use std::io::Write;
        let line=format!("{}|batch {} {} {} {} {} {w} {h} {} {} {} {} {} {} {} {} {} x{hex}\n",
            std::thread::current().name().unwrap(),scene.scope.0,scope,header.session,header.revision,
            generation,source.len(),size.session,size.revision,size.node,size.generation,size.width.to_bits(),
            size.height.to_bits(),sizes.len(),verdict as u32);
        std::fs::OpenOptions::new().append(true).open(path).unwrap().write_all(line.as_bytes()).unwrap();
    }
}
