use exact_game_core::{Rect,ViewId};

#[derive(Default)]
struct View {
    id: ViewId,
    anchors: Vec<(String,Rect)>,
    anchor_revision: Option<AnchorRevision>,
}
struct Visit<'a> {view: &'a View}
include!("anchorkey_def.rs");

fn main() {
    // All views have the same id. Retain the old optional revisions
    // across appends, copies, dropping a view and constructing a new one.
    let mut views = [View::default(),View::default(),View::default()];
    let mut kept = Vec::new();
    let names = ["wallet","", "clé", "ready","missing"];
    for (index, action, field, x) in [
        (0,0,0,0.0), (1,0,0,0.0), (0,1,0,12.0), (0,0,0,0.0), (1,1,0,12.0),
        (0,1,0,24.0), (0,1,1,1.0), (2,1,2,-0.0), (0,1,2,-2.5), (1,1,3,7.0),
        (1,2,0,0.0), (1,1,0,12.0), (0,0,0,0.0), (2,1,2,16.0), (0,2,0,0.0),
        (2,0,0,0.0), (0,1,0,12.0), (2,2,0,0.0), (1,0,0,0.0), (0,0,0,0.0)
    ] {
        let v = &mut views[index];
        let rect=Rect{x,y:-x,width:1.0,height:4.0};
        for n in [index as u32,action,field as u32,x.to_bits()] {eprintln!("{n}");}
        match action {
            1 => *v=std::mem::take(v).with_anchor(names[field],rect),
            2 => *v=View::default(),
            _ => (),
        }
        assert_eq!(v.id, ViewId(0));
        kept.push(v.anchor_revision.clone());
        println!("{}",v.anchors.len());
        println!("{}",u32::from(v.anchor_revision.is_some()));
        for name in names {
            let item=Visit{view:v}.anchor(name);
            println!("{}",u32::from(item.is_some()));
            let r=item.unwrap_or_default();
            for value in [r.x,r.y,r.width,r.height] {println!("{}",value.to_bits());}
        }
        for last in &kept {println!("{}",u32::from(*last==v.anchor_revision));}
    }
}
