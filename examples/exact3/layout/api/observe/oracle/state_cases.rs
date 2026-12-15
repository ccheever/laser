#[test]
fn state_vectors() {
    let mut j=LayoutJob::new(u64::MAX,22,SimpleTree::default(),SolverRegistry::new(|_,_|unreachable!()));
    for phase in 0..3 {
        if phase==1 {
            let k=NodeKey{index:8,generation:1};
            let p=NodeKey{index:3,generation:2};
            let space=j.arena().intern_space(&ConstraintSpace::default(),&SubtreeDeps::default());
            let f=j.arena().insert(Fragment{node:k,key:(space,Epoch(7)),..Default::default()});
            j.state.caches.cache_for(&j.state.arena,k).observed=Some(Box::new(ObservedNode{
                parent:Some(p),parent_epoch:Epoch(50),parent_run:21,run_serial:17,accepted:Some(f),standing:1,
                questions:vec![(Solver::Flex,ObservedAnswer::Measure{space,fragment:f})],..Default::default()
            }));
            j.state.accepted_roots.insert(p,(space,Solver::Grid,f));
            j.state.patched_live.insert(k,(f,vec![p]));
            j.state.patched_above.insert(k,3);
            j.state.patched_above.insert(p,2);
            j.state.accepted=Some(f);
        }
        if phase==2 {
            j.state.txn.active=true;
            j.state.txn.turn_begun=true;
            j.applying=true;
            j.state.txn.legacy_saved=true;
            j.state.patched_live.insert(NodeKey::default(),(FragmentId(17),Vec::new()));
        }
        // Only the small, committed standalone fixtures use packed spans.
        let mut data=Vec::new();
        let d=Dump::input(&j,|text| {
            let span=((data.len() as u64)<<32)|text.len() as u64;
            data.extend_from_slice(text.as_bytes());
            span
        });
        let text=j.state_text();
        let mut bytes=Vec::new();
        for words in [&d.m,&d.rows,&d.questions,&d.counts,&d.checks] {
            bytes.extend(u32::try_from(words.len()).unwrap().to_le_bytes());
            for w in words {bytes.extend(w.to_le_bytes());}
        }
        for words in [&d.pending,&d.held] {
            bytes.extend(u32::try_from(words.len()).unwrap().to_le_bytes());
            for w in words {bytes.extend(w.to_le_bytes());}
        }
        for s in [data.as_slice(),text.as_bytes()] {bytes.extend(u32::try_from(s.len()).unwrap().to_le_bytes());bytes.extend(s);}
        std::fs::write(format!("{}-{phase}",std::env::var("OBS_ROWS").unwrap()),bytes).unwrap();
    }
    // Synthetic mismatches are intentional. Leave no invalid releases to poll.
    j.state.patched_live=Default::default();
    j.state.caches=Default::default();
    j.state.accepted_roots=Default::default();
    j.state.accepted=None;
}
