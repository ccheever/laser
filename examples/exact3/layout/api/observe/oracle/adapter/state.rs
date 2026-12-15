use super::{obs_wire,ObservedAnswer};
use crate::*;
mod compare;

#[derive(Default)]
struct Dump {
    m:Vec<u64>, rows:Vec<u64>, questions:Vec<u64>, counts:Vec<u64>, checks:Vec<u64>,
    pending:Vec<u32>, held:Vec<u32>, data:Vec<u8>,
}
fn leaf(bytes:&mut Vec<u8>,text:String)->u64 {
    let start=u32::try_from(bytes.len()).expect("dump offset");
    let len=u32::try_from(text.len()).expect("dump length");
    start.checked_add(len).expect("dump exceeds the byte loan");
    let span=(u64::from(start)<<32)|u64::from(len);
    bytes.extend(text.as_bytes());
    span
}
fn id(x:FragmentId)->u64 {(1<<32)|x.0 as u64}

impl Dump {
    fn input(j:&LayoutJob)->Self {
        let mut d=Self::default();
        let s=&j.state;
        let t=&s.txn;
        let arena=&s.arena;
        let mut text=String::new();
        j.tree.state_text(&mut text);
        let tables=s.shaping.as_ref().map(|store|store.tables());
        let (counts,held,queued)=arena.references();
        let data=&mut d.data;
        d.m=vec![s.session,s.generation,leaf(data,text),leaf(data,format!("{:?}",j.tree.calc.expressions)),
            s.accepted.map_or(0,id),t.active as u64,t.turn_begun as u64,t.dirty.len() as u64,
            t.dirty_set.len() as u64,t.undo.len() as u64,t.ancestor_undo.is_some() as u64,
            t.recycled.len() as u64,t.observed_saved.len() as u64,t.roots_saved.len() as u64,
            t.patched_saved.len() as u64,t.legacy_saved as u64,leaf(data,format!("{:?}",t.removed_on_commit)),
            leaf(data,format!("{:?}",t.retired)),t.scratch_heap.len() as u64,t.scratch_queued.len() as u64,
            t.scratch_solved.len() as u64,s.current.is_some() as u64,s.retired.borrow().len() as u64,
            s.reclaim_next as u64,j.writes.len() as u64,j.applying as u64,tables.map_or(0,|x|x.shapes.len()) as u64,
            tables.map_or(0,|x|x.shape_order.len()) as u64,queued as u64];
        for (key,cache) in s.caches.nodes() {
            if let Some(o)=cache.observed.as_ref() {
                d.rows.extend([1,obs_wire::key(key),leaf(data,obs_wire::parent_text(o.parent)),o.parent_epoch.0,o.parent_run,
                    o.run_serial,o.ineligible as u64,o.has_patched_descendant as u64,o.standing as u64,o.lost as u64,
                    o.accepted.map_or(0,id),o.accepted.map_or(0,|i|leaf(data,format!("{:?}",arena.get(i)))),
                    d.questions.len() as u64,o.questions.len() as u64]);
                for (solver,answer) in &o.questions {
                    let fragment=match answer {
                        ObservedAnswer::Layout{fragment,..}|ObservedAnswer::Measure{fragment,..}=>id(*fragment),
                        ObservedAnswer::Intrinsic(_)=>0,
                    };
                    d.questions.extend([leaf(data,format!("{solver:?}")),leaf(data,obs_wire::answer_text(answer)),fragment]);
                }
            }
        }
        for (key,(space,solver,i)) in s.accepted_roots.nodes() {
            d.rows.extend([2,obs_wire::key(key),leaf(data,format!("{space:?}")),leaf(data,format!("{solver:?}")),id(*i),
                leaf(data,format!("{:?}",arena.get(*i))),0,0,0,0,0,0,0,0]);
        }
        for (key,(i,chain)) in s.patched_live.nodes() {
            d.rows.extend([3,obs_wire::key(key),id(*i),leaf(data,format!("{chain:?}")),0,0,0,0,0,0,0,0,0,0]);
        }
        for (key,k) in s.patched_above.nodes() {
            d.rows.extend([4,obs_wire::key(key),*k as u64,0,0,0,0,0,0,0,0,0,0,0]);
        }
        if let Some(tables)=tables {
            for check in &tables.checking {d.checks.push(leaf(data,format!("{check:?}")));}
            d.pending.extend(tables.pending.values().map(|v|u32::try_from(v.len()).expect("pending ticket count")));
        }
        for (k,n) in counts {d.counts.extend([k.0 as u64,n as u64]);}
        d.held.extend(held.iter().map(|f|f.0));
        for (_,cache) in s.caches.iter() {d.held.extend(cache.held().map(|i|i.0));}
        d
    }
}
