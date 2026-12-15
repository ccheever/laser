impl Dump {
    fn render(job:&LayoutJob)->String {
        let mut leaves=Vec::new();
        let d=Self::input(job,|text| {
            leaves.push(text);
            leaves.len() as u64
        });
        let mut order=vec![0;d.rows.len()/14];
        let mut owners=vec![0;order.len()+d.questions.len()/3+d.held.len()+1];
        let mut plan=vec![0;2+2*leaves.len()];
        let mut literals=Vec::new();
        // Keep foreign strings in their original allocations. K chooses
        // the exact insertion points, including ties and reordered rows.
        let mut window=vec![0;512];
        loop {
            plan[0]=literals.len() as u64;
            let size=observe_k::la_obs_state_plan(&d.m,&d.rows,&d.questions,&d.counts,&d.checks,
                &d.pending,&d.held,&[],&mut order,&mut owners,&mut window,&mut plan).unwrap();
            assert_ne!(size,0);
            let remaining=usize::try_from(size).unwrap()-literals.len();
            literals.extend_from_slice(&window[..remaining.min(window.len())]);
            if remaining<=window.len() {break;}
            window.resize((remaining-window.len()).min(16*1024*1024),0);
        }
        let mut out=Vec::with_capacity(literals.len()+leaves.iter().map(String::len).sum::<usize>());
        let mut start=0;
        for pair in plan[2..].chunks_exact(2) {
            let end=usize::try_from(pair[0]).unwrap();
            out.extend_from_slice(&literals[start..end]);
            out.extend_from_slice(leaves[pair[1] as usize-1].as_bytes());
            start=end;
        }
        out.extend_from_slice(&literals[start..]);
        String::from_utf8(out).unwrap()
    }
}
