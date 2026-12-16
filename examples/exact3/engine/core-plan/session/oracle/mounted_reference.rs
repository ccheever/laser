// The stock accessors and install_region work on loans. Keep their
// erased outer and window payloads, with scalar identities for the
// live tree and the reader set in this harness.
use super::record;
use core::any::Any;
use exact_plan::Plan;
use exact_core_plan::WINDOWS;

struct Windows;
mod list {
    pub mod forest {
        pub struct Payload {
            pub windows: super::super::Windows,
            pub program: Box<dyn core::any::Any>,
        }
    }
}

struct Link { fns: Operations }
struct Operations { install: fn(&mut dyn Any, Box<dyn Any>, &mut usize) }
type Rows = Option<(Link, Box<dyn Any>)>;
struct MountedRegion {
    program: Box<dyn Any>,
    live: usize,
    reads: usize,
    rows: Rows,
}
enum RegionChange {
    Whole { reads: usize, live: usize, rows: Rows },
    Rows(Box<dyn Any>),
    WithWindows(Box<dyn Any>),
}
include!("stock_mounted.rs");

fn loans(kept: bool) -> Rows {
    let install=|current:&mut dyn Any, patch:Box<dyn Any>, live:&mut usize| {
        *current.downcast_mut::<usize>().unwrap() = *patch.downcast::<usize>().unwrap();
        *live+=1;
    };
    kept.then(|| (Link {fns:Operations{install}},Box::new(1usize) as Box<_>))
}

fn observe(name:&str, r:&MountedRegion, positions:bool) {
    for selection in [0,WINDOWS] {
        let program=if selection==0 { r.program::<0>() } else {r.program::<WINDOWS>()};
        let id=if program.is::<list::forest::Payload>() {1}
            else {*program.downcast_ref::<u64>().unwrap()};
        record(name,139,"",&[],&[0,selection as u64],0,&[id]);
        let windows=selection!=0 && r.windows().is_some();
        record(name,139,"",&[],&[1,selection as u64],0,&[windows as u64]);
    }
    for (member,value) in [(2,r.rows.is_some()),(3,r.live!=0),(4,r.reads!=0),(5,true),(6,true),(7,positions)] {
        record(name,139,"",&[],&[member,0],0,&[value as u64]);
    }
    for offered in [false,true] {
        let id = r.windows().and_then(|_| offered.then_some(2)).unwrap_or(1);
        record(name,141,"",&[],&[offered as u64],0,&[id]);
    }
}

pub fn cases(plan:&Plan) {
    for flags in 0..8 {
        let kept=flags&1!=0;
        let forest=flags&2!=0;
        let positions=flags&4!=0;
        let name=&format!("mounted_region_{flags}");
        let _s=super::launch(name,plan,0.,true).unwrap();
        let program:Box<dyn Any>=if forest {
            Box::new(list::forest::Payload {windows:Windows,program:Box::new(2u64)})
        } else { Box::new(1u64) };
        let mut r=MountedRegion {program,live:1,reads:1,rows:loans(kept)};
        record(name,138,"",&[],&[kept as u64,forest as u64,positions as u64],0,&[]);
        observe(name,&r,positions);
        for next in [true,false,true] {
            if r.rows.is_some() {
                let prior=r.live;
                r.install_region(RegionChange::Rows(Box::new(9usize)));
                assert_eq!(r.live,prior+1);
                record(name,140,"",&[],&[1,0],0,&[]);
                observe(name,&r,positions);
            }
            r.install_region(RegionChange::Whole {reads:3,live:4,rows:loans(next)});
            record(name,140,"",&[],&[0,next as u64],0,&[]);
            observe(name,&r,positions);
        }
    }
}
