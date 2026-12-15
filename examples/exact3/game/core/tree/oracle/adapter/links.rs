use crate::tree_abi as k;

fn bits(e: Option<Entity>) -> u64 {
    e.map_or(u64::MAX, |v| v.index as u64 | (v.generation as u64) << 32)
}

fn entity(id:u64) -> Option<Entity> {
    (id!=u64::MAX).then_some(Entity {index:id as u32,generation:(id>>32) as u32})
}

fn flags(_h:&Hier) -> u64 {
    #[cfg(debug_assertions)]
    return _h.faults.get();
    #[cfg(not(debug_assertions))]
    0
}

fn fields(l:Links)->[Option<Entity>;5] {
    [l.parent,l.prev,l.next,l.first,l.last]
}

fn publish(w:&mut World, e:Entity, old:Links, after:Links) {
    match k::gc_world_forge_links(&fields(old).map(bits),&fields(after).map(bits)).unwrap() {
        0=>{},
        1=>drop(w.store.remove::<Links>(e)),
        2=>w.store.insert(e,after),
        _=>unreachable!(),
    }
}

fn splice(w:&mut World,child:Entity,parent:Option<Entity>) {
    let c=links(w,child);
    let last=parent.and_then(|e|links(w,e).last);
    for i in 0..6 {
        let p=k::gc_tree_patch(i,bits(Some(child)),bits(c.parent),bits(c.prev),
            bits(c.next),bits(parent),bits(last),w.hier.fault(HierFault::DetachKeepsLast)).unwrap();
        if let Some(e)=entity(p.entity) {
            let old=links(w,e);
            let [a,b,c,d,f]=fields(old).map(bits);
            let r=k::gc_tree_links(a,b,c,d,f,p.field,p.value,p.prev).unwrap();
            publish(w,e,old,Links { parent:entity(r.parent), prev:entity(r.prev),
                next:entity(r.next),first:entity(r.first),last:entity(r.last) });
        }
    }
}

fn after(w:&World,x:Entity,top:Entity)->Option<Entity> {
    let mut at=x;
    let mut climbing=false;
    loop {
        let l=links(w,at);
        let step=k::gc_world_descendants(bits(Some(top)),bits(Some(at)),bits(l.parent),
            bits(l.next),bits(l.first),climbing).unwrap();
        match entity(step.climb) {
            Some(up)=>{at=up;climbing=true;}
            None=>return entity(step.value),
        }
    }
}
