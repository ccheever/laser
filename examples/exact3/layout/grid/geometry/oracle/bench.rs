use std::hint::black_box;
use std::time::Instant;
mod reference {
    include!(concat!(env!("GRID_REF"), "/src/style.rs"));
}
mod adapter {
    include!("adapter/style.rs");
}
include!(concat!(env!("GEOMETRY_WORK"), "/fixture.rs"));

fn sample(k: bool, integrated: bool, n: usize) -> (u128,u64) {
    let mut total=0u64;
    let start=Instant::now();
    if integrated {
        for i in 0..n {
            let mut style=source(vec![length(30.);4],vec![length(10.);4]);
            style.grid_container.justify_items=GridAlignment::SelfEnd{safe:i%2==0};
            let (tree,root,_)=fixture(style,16);
            let mut registry=SolverRegistry::new(|_,kind| Ok(Box::new(Leaf(kind.clone()))));
            if k { grid_with_geometry::register_grid(&mut registry); }
            else { exact_layout_grid::register_grid(&mut registry); }
            let mut job=LayoutReleases::default().into_job(1,1,tree,registry);
            let (id,credit,_)=run(&mut job,root,16);
            total+=credit;
            for (p,s) in geometry(&job,id) {
                for x in [p.x,p.y,s.width,s.height] {
                    total=total.wrapping_mul(31).wrapping_add(x.raw() as u64);
                }
            }
        }
    } else {
        let choices=[GridAlignment::Safe(AlignSelf::Normal), GridAlignment::SelfEnd{safe:false},
            GridAlignment::Left{safe:true},GridAlignment::default()];
        for i in 0..n {
            let a=black_box(choices[i%4]);
            let p=black_box(Writing{mode:WritingMode::VerticalRl,direction:Direction::Rtl});
            let c=black_box(Writing::default());
            let axis=black_box((i>>2)&1);
            let (tag,safe)=if k { adapter::resolve_alignment(a,AlignSelf::Center,axis,p,c) }
                else { reference::resolve_alignment(a,AlignSelf::Center,axis,p,c) };
            total+=tag as u64 + (safe as u64)*256;
        }
    }
    (start.elapsed().as_nanos(),total)
}

fn main() {
    let integrated=matches!(std::env::args().nth(1).unwrap().as_str(),"solve"|"joined-solve");
    let iterations=if integrated {128} else {524288};
    let run=|k|sample(k,integrated,iterations);
    if let Some(arm)=std::env::args().nth(2) {
        println!("{}",run(arm=="k").1);
        return;
    }
    assert_eq!(run(false).1,run(true).1);
    println!("pair,first,iterations,rust_ns,k_ns,rust_control_ns,checksum");
    for pair in 1..=15 {
        let k_first=pair%2==0;
        let a=run(k_first);
        let b=run(!k_first);
        let control=run(false);
        assert_eq!(a.1,b.1);
        assert_eq!(a.1,control.1);
        let (r,k,order)=if k_first {(b,a,"k")} else {(a,b,"rust")};
        println!("{pair},{order},{iterations},{},{},{},{}",r.0,k.0,control.0,r.1);
    }
}
