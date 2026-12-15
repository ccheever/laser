use super::*;
use crate::job::CacheInput;
use std::rc::Rc;

pub(super) fn key(n:NodeKey)->u64 { n.index as u64 | ((n.generation as u64)<<32) }
fn id(f:FragmentId)->u64 { (1<<32) | f.0 as u64 }
fn unit(x:Option<LayoutUnit>)->u64 { x.map_or(0,|v|(1<<32)|v.raw() as u32 as u64) }
fn intrinsic(q:&mut [u64],x:IntrinsicInput) {
    q[2..9].copy_from_slice(&[x.epoch.0,x.env.0,(x.writing.mode as u64)<<32|x.writing.direction as u64,
        unit(x.percent_basis[0]),unit(x.percent_basis[1]),unit(x.definite_block),
        x.ignore_preferred_inline_size as u64|((x.ignore_inline_bounds as u64)<<1)]);
}
pub(super) fn sizes(x:MinMaxSizes)->u64 { ((x.min_content.raw() as u32 as u64)<<32)|x.max_content.raw() as u32 as u64 }
pub(super) fn question(s:Solver,a:&ObservedAnswer)->[u64;10] {
    let mut q=[0;10];
    q[0]=s as u64;
    match a {
        ObservedAnswer::Layout{space,fragment}|ObservedAnswer::Measure{space,fragment}=>{
            q[1]=matches!(a,ObservedAnswer::Measure{..}) as u64;
            q[2]=space.0 as u64;
            q[9]=fragment.0 as u64;
        }
        ObservedAnswer::Intrinsic(i)=>{ q[1]=2; intrinsic(&mut q,i.input); q[9]=sizes(i.sizes); }
    }
    q
}
pub(super) fn row(obs:Option<&ObservedNode>)->[u64;74] {
    let mut r=[0;74];
    if let Some(o)=obs {
        r[..14].copy_from_slice(&[o.parent.is_some() as u64,o.parent.map_or(0,key),o.parent_epoch.0,o.parent_run,
            o.run_serial,o.pending_epoch.0,o.pending_run,o.pending_matched as u64,o.ineligible as u64,
            o.has_patched_descendant as u64,o.questions.len() as u64,o.standing as u64,o.lost as u64,o.accepted.map_or(0,id)]);
        for (p,(solver,a)) in r[14..].chunks_exact_mut(10).zip(&o.questions) {p.copy_from_slice(&question(*solver,a));}
    }
    r
}
pub(super) fn event<T:LayoutTree>(job:&LayoutJob<T>,caller:Option<(NodeKey,Solver,Epoch,u64)>,node:NodeKey,
        solver:Solver,kind:CacheInput,answer:FrameAnswer,node_run:Option<u64>,force:bool)->[u64;28] {
    let mut e=[0;28];
    e[0]=solver as u64;
    match kind {
        CacheInput::Box(k,s,_)=>{e[1]=k as u64;e[2]=s.0 as u64;}
        CacheInput::Intrinsic(x)=>{e[1]=2;intrinsic(&mut e,x);}
    }
    match answer {
        FrameAnswer::Layout(f)=>e[9]=f.0 as u64,
        FrameAnswer::Intrinsic(s)=>{e[27]=1;e[9]=sizes(s);}
    }
    e[10]=key(node);
    if let Some((p,s,ep,run))=caller {
        e[11..16].copy_from_slice(&[1,key(p),s as u64,ep.0,run]);
        if job.tree.contains(node) {
            let style=job.tree.style(node);
            e[19]=style.display as u64;
            e[20]=style.position as u64;
        }
    }
    e[16]=node_run.is_some() as u64;
    e[17]=node_run.unwrap_or(0);
    e[18]=force as u64;
    if let Some(m)=job.state.bookmarks.get(&node) {e[21]=id(m.fragment);e[22]=m.serial;}
    let txn=&job.state.txn;
    if let Some(&(f,run))=txn.isolated.get(&node) {e[23]=id(f);e[24]=run;}
    e[25]=job.state.pass_serial;
    e[26]=txn.active as u64 | ((txn.inserted(node) as u64)<<1) | ((txn.observed_saved.contains(&node) as u64)<<2);
    e
}
