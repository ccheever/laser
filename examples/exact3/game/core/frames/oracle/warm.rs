// One complete loan per vector. The generated ABI forwards the slices.
#[allow(dead_code)]
mod k { include!(env!("FRAME_ABI")); }
fn main() {
    for case in include_str!("warm.txt").lines() {
        let mut words=case.split_whitespace();
        let instance=words.next().unwrap()!="entity";
        let [n, changed, writes, probes]:[usize;4]=words.map(|s|s.parse().unwrap()).collect::<Vec<_>>().try_into().unwrap();
        let mut rows=vec![0u64;10*n];
        let mut hints=vec![0u64;3*n];
        let mut edits=vec![0u64;10*writes];
        for i in 0..n {
            let owner=if instance { i/2 } else { i };
            let value=if owner<changed && (!instance || i%2==0) {9} else {8};
            let kind=u64::from(instance);
            rows[10*i..10*i+10].copy_from_slice(&[kind,owner as u64,5*kind,1+kind*(i%2) as u64,
                5,8,owner as u64,8,7,1-kind]);
            hints[3*i..3*i+3].copy_from_slice(&[i as u64,5,value]);
        }
        let got=k::gc_frames_warm(&rows,n.try_into().unwrap(),&hints,&mut edits).unwrap();
        assert_eq!(got.status,0,"{case}");
        assert_eq!(got.changed as usize,changed);
        assert_eq!(got.kept as usize,n-changed);
        assert_eq!(got.probes as usize,probes);
        assert_eq!(got.releases as usize,if instance {0} else {changed});
        for (i,edit) in edits.chunks_exact(10).enumerate() {
            let slot=if instance {2*i} else {i};
            let at=10*slot;
            assert_eq!(edit[..4],rows[at..at+4]);
            assert_eq!(edit[4..],[2,slot as u64,5,i as u64,9,u64::from(!instance)]);
        }
        println!("{case}");
    }
}
