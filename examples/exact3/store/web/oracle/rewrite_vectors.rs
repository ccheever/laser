pub(crate) fn rewrite_vectors() {
    use crate::space::{case,Fixture,literal};
    fn run_one(f:&mut Fixture,file:u32,key:u8,size:usize)->Run {
        let mut r=Rewrite::new(file,1,Job::all(0),[false;2],0);
        f.bytes.borrow_mut().insert(file,vec![]);
        let mut rows=Rows::default();
        rows.apply(&[key],Some(&vec![file as u8;size]));
        r.slice(f,(&[],&[]),&rows,16384).unwrap();
        r.tree.run(r.ready().unwrap(),(r.max_key,r.last,r.deletes,r.rows),0)
    }
    fn capture(r:&Rewrite)->String {
        let stage=match r.stage{Stage::Rows=>0,Stage::Index=>1,Stage::Ready{..}=>2};
        literal(&[r.offset,r.flushed,stage,r.written as u64,r.rows,r.deletes,r.stretch,r.adjacent,
            r.max_key as u64,r.kept as u64,r.out.len() as u64,r.pending.len() as u64,r.ready().is_some() as u64]
            .into_iter().flat_map(u64::to_le_bytes).collect::<Vec<_>>())
    }
    for i in 0..72 {
        let mut f=Fixture::new();
        let mut r=Rewrite::new(40,1,Job::all(0),[false;2],0);
        let mut rows=Rows::default();
        let count=i/18;
        for j in 0..count{rows.apply(&[b'a'+j as u8],Some(b"xyz"));}
        f.bytes.borrow_mut().insert(40,vec![]);
        let budget=[0,1,15,16,17,20,25,26,27,30,31,34,40,52,68,95,118,200][i%18];
        r.slice(&mut f,(&[],&[]),&rows,budget).unwrap();
        case("rwstep",i);
        println!("\treturn sw_test_rw_step(count: {count}, budget: {budget}, want: {})",capture(&r));
    }
    for i in 0..36 {
        let mut f=Fixture::new();
        f.bytes.borrow_mut().insert(40,vec![]);
        let mut r=Rewrite::new(40,1,Job::all(0),[false;2],0);
        let gap=[1,4,11,16,17,20][i%6];
        let budget=[1,15,16,17,32,63][i/6];
        r.offset=(RUN_FLUSH_BYTES-gap) as u64;
        r.written=if i%3==0{5}else{0};
        r.stage=Stage::Ready{checksum:12};
        r.slice(&mut f,(&[],&[]),&Rows::default(),budget).unwrap();
        case("rwmove",i);
        println!("\treturn sw_test_rw_move(gap: {gap}, budget: {budget}, written: {}, want: {})",if i%3==0{5}else{0},capture(&r));
    }
    for i in 0..96 {
        let mut f=Fixture::new();
        let mut rows=Rows::default();
        let mut r=Rewrite::new(40,1,Job::all(3),[false;2],0);
        r.pending.clear();
        r.offset=16;
        f.bytes.borrow_mut().insert(40,vec![]);
        let keys=[1+i%3,1+i/3%3,1+i/9%3,1+i/27%3].map(|n|n as u8);
        let frozen=i%4!=0;
        if frozen{rows.apply(&[keys[0]],Some(&[1]));}
        let runs:Vec<_>=(1..4).map(|j|run_one(&mut f,10+j as u32,keys[j],1+j)).collect();
        let budget=1+i%16;
        r.slice(&mut f,(&runs,&[]),&rows,budget).unwrap();
        let mut advanced=0;
        for j in 0..3{if r.cursors[j].entry().is_none(){advanced|=2<<j}}
        case("rwpick",i);
        println!("\treturn sw_test_rw_pick(keys: {}, frozen: {frozen}, budget: {budget}, advanced: {advanced}, key: {}, rows: {}, block: {}, stage: {})",literal(&keys),r.after[0],r.rows,r.block.bytes.len(),!matches!(r.stage,Stage::Rows));
    }
    for i in 0..48 {
        let mut f=Fixture::new();
        let mut rows=Rows::default();
        let mut r=Rewrite::new(40,1,Job::all(0),[false;2],0);
        r.pending.clear();
        r.offset=16;
        f.bytes.borrow_mut().insert(40,vec![]);
        let value=i&1!=0;
        let older=i&2!=0;
        let full=i&4!=0;
        let saved=i&8!=0;
        let size=1+i/16;
        if full{r.block.push(b"!",Some(&vec![0;4085]),None,None);}
        r.kept=saved;
        r.stretch=1;
        r.adjacent=1;
        r.deletes=1;
        r.rows=1;
        rows.apply(&[b'x'],value.then_some(&b"abc"[..size]));
        let behind=if older{vec![run_one(&mut f,11,b'x',1)]}else{vec![]};
        r.slice(&mut f,(&[],&behind),&rows,1).unwrap();
        case("rwrow",i);
        println!("\treturn sw_test_rw_row(value: {value}, older: {older}, full: {full}, saved: {saved}, size: {size}, want: {})",capture(&r));
    }
}
