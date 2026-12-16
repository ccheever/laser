
// Inserted only into the two disposable publisher modules for this probe.
// A legal revision header with malformed private payloads exercises timing
// that the public encoder cannot produce.
#[test]
fn deferred_private_revision() {
    let mut outcomes=Vec::new();
    for defect in 0..4 {
        let mut p=Publisher::new(7,1).unwrap();
        let first=p.make(None,&Tables::default()).unwrap().unwrap();
        p.acknowledge(&exact_scene::Acknowledgement::new(7,first.header.revision,1)).unwrap();
        let mut snapshot=p.snapshot().clone();
        let clean=p.empty_delta(&[]).unwrap();
        let mut bad=clean.clone();
        if defect==0 {
            bad.header.roots=1;
        } else if defect==1 {
            let mut n=Node::new(1,1,0,0,0.,0.,10.,10.);
            n.children_offset=u32::MAX;
            n.children_count=1;
            bad.header.tables|=Header::table_bit(Table::Node as u32);
            bad.nodes.push(n);
        } else {
            let mut e=Entry::new(7,0,0,0,0,1,0,0);
            e.url_offset=if defect==2 {0} else {u32::MAX};
            e.url_count=1;
            bad.header.tables|=Header::table_bit(Table::Entry as u32);
            bad.entries.push(e);
            bad.utf8.push(0x80);
        }
        let mut queue=Behind::default();
        outcomes.push({ FOLD_BAD });
        RETAIN_BAD
        let error=queue.each(&mut snapshot).unwrap_err();
        outcomes.push(error);
    }
    std::fs::write(std::env::var_os("CE_BAD").unwrap(),outcomes.join("\n")).unwrap();
}
