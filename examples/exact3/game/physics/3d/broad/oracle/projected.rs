fn describe(t:&Tree,w:&mut Vec<u32>){
    let r=t.loan();
    w.extend([r.root as u32,r.nodes as u32,r.free as u32,r.slots,r.moved,r.pairs,r.listed as u32,r.partial,r.visits as u32]);
    let mut hash=2166136261u32;
    let mut take=|x:u32|hash=(hash^x).wrapping_mul(16777619);
    for i in 0..r.nodes{
        let slot=&t.words[(i/2) as usize];
        let row=if i&1==0{slot.even}else{slot.odd};
        let b=row.laser_field_box;
        for v in [b.lo,b.hi]{take(v.x.to_bits());take(v.y.to_bits());take(v.z.to_bits());}
        take(row.parent as u32);take(row.left as u32);take(row.right as u32);take(row.height);take(row.first);
    }
    for i in 0..r.free{
        let slot=&t.words[(i/2) as usize];
        take(if i&1==0{slot.first as u32}else{slot.second as u32});
    }
    for i in 0..r.slots{take(t.words[i as usize].leaf as u32);}
    for &x in &t.moves[..r.moved as usize]{take(x);}
    for &x in &t.pairs[..r.pairs as usize*2]{take(x);}
    w.push(hash)
}

fn slot_extent(view:&Derived,limit:u32)->usize {
    view.slot_snapshot(limit).1
}

fn neighbor_list(index:&Derived,id:u32,mode:u32)->Vec<Pair>{
    let mut output=vec![];
    index.neighbors(id,mode,|j|j%2==0,&mut output);
    output
}

type ProbeCold=KColdNeighbors;

use crate::broadphase::joint_update as apply_probe;

type SavedProbe=SavedView;
