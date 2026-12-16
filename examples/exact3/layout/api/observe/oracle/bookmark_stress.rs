// Run unchanged in a scratch copy of each job, with a fresh table per epoch.
#[test]
fn bookmark_stress() {
    use std::io::{BufWriter,Write};
    let mut out=BufWriter::new(std::fs::File::create(std::env::var("OBS_STREAM").unwrap()).unwrap());
    let job=LayoutJob::new(1,1,SimpleTree::default(),SolverRegistry::new(|_,_|unreachable!()));
    let arena=job.arena();
    let mut queue=arena.release_queue();
    let mut jobs=Bookmarks::default();
    let mut seed=151219u64;
    for step in 0..1_000_000 {
        seed^=seed<<13;
        seed^=seed>>7;
        seed^=seed<<17;
        let index=match seed&7 {
            0=>0, 1=>u32::MAX, 2=>255, 3=>256, _=>((seed>>8)&4095) as u32,
        };
        let generation=[0,1,0x7fffffff,u32::MAX][((seed>>20)&3) as usize];
        let node=NodeKey{index,generation};
        let child=match (seed>>24)&7 {
            0=>0, 1=>usize::MAX, 2=>1usize<<32, 3=>u32::MAX as usize, _=>seed as usize,
        };
        match (seed>>32)&7 {
            0|1=>jobs.keep(arena,node,FragmentId(seed as u32),seed),
            2=>jobs.remove(arena,&node),
            3|4=>if let Some(m)=jobs.get_mut(&node) {m.changed(child,seed.rotate_left(17) as usize);},
            5|6=>jobs.overlay(&node,child),
            _=>(),
        }
        let mut emit=|word:u64|out.write_all(&word.to_le_bytes()).unwrap();
        emit(seed);
        if let Some(m)=jobs.get(&node) {
            let (first,end)=m.dirty_range();
            emit(1);
            emit(m.fragment.0 as u64);
            emit(m.serial);
            emit(first as u64);
            emit(end as u64);
            emit(m.overlays.len() as u64);
            for &k in m.overlays.iter() {emit(k as u64);}
        } else {emit(0);}
        if (step+1)%25000==0 {jobs.clear(arena);}
        emit(jobs.is_empty() as u64);
        emit(queue.drain(usize::MAX) as u64);
    }
    out.flush().unwrap();
}
