// Project the same tables that component_scopes reads. These are synthetic
// component graphs, without unrelated validation tables in the full plan.
use exact_core_regions::template::{component_scopes, ComponentScope};
use exact_plan::*;
use std::{hint::black_box, time::Instant};
use crate::ffi;

include!("projection.rs");

fn chain(n: u32, depth: u32, open: bool) -> Plan {
    let mut p = Plan::default();
    for i in 0..2*n {
        p.regions.push(RegionsRow {
            parent: None, arm: None, order:i, kind:RegionKind::When,
            subject:Code::default(), key:Code::default(),
            arms:ArmsRange{start:i,len:1},
        });
        p.arms.push(ArmsRow{region:RegionsId(i)});
    }
    for i in 0..n {
        let last = (i+1)%depth==0 || i+1==n;
        let through = if last { i+1-depth } else { i+1 };
        p.component_defs.push(ComponentDefsRow {
            name:StrId(i), arm:ArmsId(i), props:Default::default(),
        });
        p.component_uses.push(ComponentUsesRow {
            def:ComponentDefsId(through),parent:None,arm:Some(ArmsId(i)),order:i,
            args:Default::default(),
        });
        p.component_use_frames.push(ComponentUseFramesRow {
            use_id:ComponentUsesId(i),action_args:Default::default(),slot_arm:Some(ArmsId(n+i)),
        });
        p.component_slots.push(ComponentSlotsRow {
            def:ComponentDefsId(i),arm:Some(ArmsId(if open && last { i } else { n+i })),
            parent:None,order:i,
        });
    }
    // Put the seed last on the pending stack to exercise deferred edges.
    p.component_slots.reverse();
    p
}

fn wire(s: &ComponentScope) -> u32 {
    s.slot_arm.map_or(u32::from(s.captured), |a| a.0+2)
}

fn projected(t:&[Vec<u32>;6]) -> Vec<u32> {
    let [defs, parents, uses, frames, captured, slots] = t;
    let mut rows=vec![0;uses.len()/2];
    let mut work=vec![0;defs.len()+2*parents.len()];
    assert!(ffi::cr_component_scopes(defs,parents,uses,frames,captured,slots,&mut rows,&mut work).unwrap());
    rows
}

fn adapted(p:&Plan)->Vec<ComponentScope> {
    projected(&cr_tables(p)).into_iter().map(|tag|ComponentScope {
        captured:tag!=0,slot_arm:tag.checked_sub(2).map(ArmsId),
    }).collect()
}

pub fn run(bench:bool)->usize {
    let mut cases=0;
    if bench {println!("definitions,depth,round,rust_ns,k_ns,projected_ns,rows");}
    for (n,depth) in [(250,250),(500,500),(1000,1000),(2000,2000),
                      (64,16),(2000,16),(8000,16),(32000,16)] {
        for open in [true,false] {
            let plan=chain(n,depth,open);
            let expected:Vec<_>=component_scopes(&plan).iter().map(wire).collect();
            let tables=cr_tables(&plan);
            assert_eq!(projected(&tables), expected, "definitions={n} depth={depth} open={open}");
            assert!(expected.iter().all(|&r| (r>1)==open));
            cases+=1;
            if !bench || !open {continue}
            for round in 0..17 {
                let mut ns=[0;3];
                for j in 0..3 {
                    let k=if round%2==0 {j} else {2-j};
                    let begin=Instant::now();
                    let out=match k {
                        0=>component_scopes(black_box(&plan)),
                        1=>adapted(black_box(&plan)),
                        _=>{
                            let result=projected(black_box(&tables));
                            ns[k]=begin.elapsed().as_nanos();
                            assert_eq!(result,expected);
                            continue;
                        }
                    };
                    ns[k]=begin.elapsed().as_nanos();
                    assert!(out.iter().map(wire).eq(expected.iter().copied()));
                }
                if round>=2 {
                    println!("{n},{depth},{},{},{},{},{}",round-1,ns[0],ns[1],ns[2],expected.len());
                }
            }
        }
    }
    cases
}
