fn describe(t:&Tree,w:&mut Vec<u32>){
    let r=t.loan();
    w.extend([r.root,r.nodes,r.free,r.slots,r.moved,r.pairs,r.listed as u32,r.partial,r.visits as u32]);
    let mut hash=2166136261u32;
    let mut take=|x:u32|hash=(hash^x).wrapping_mul(16777619);
    let at=|i:u32|(i/2*25+i%2*12) as usize;
    for i in 0..r.nodes{
        for &x in &t.words[at(i)..at(i)+11]{take(x);}
    }
    for i in 0..r.free{take(t.words[at(i)+11]);}
    for i in 0..r.slots{take(t.words[i as usize*25+24]);}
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
