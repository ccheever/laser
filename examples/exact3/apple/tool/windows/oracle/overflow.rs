mod k { include!("abi/windows.rs"); }
mod exact_plan {
    pub struct Id(pub u32);
    pub struct Split {pub route: Id,pub width:u32,pub min_pane:u32,pub max_pane:u32}
    pub struct Plan {pub route_splits:Vec<Split>}
}
fn main(){
    use exact_plan::*;
    std::panic::set_hook(Box::new(|_|{}));
    let mut panics=0;
    for id in [0,1,u32::MAX-1,u32::MAX]{
        let plan=Plan{route_splits:vec![Split{route:Id(3),width:55,min_pane:2,max_pane:9},
                                       Split{route:Id(id),width:15,min_pane:1,max_pane:4}]};
        let a=std::panic::catch_unwind(||original::route_split_specs(&plan)).ok();
        let b=std::panic::catch_unwind(||adapter::route_split_specs(&plan)).ok();
        if a!=b {eprintln!("split overflow divergence {id} {a:?} {b:?}");std::process::exit(1)}
        if a.is_none(){panics+=1}
    }
    println!("{panics}");
}
