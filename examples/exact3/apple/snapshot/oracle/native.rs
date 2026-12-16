use exact_apple_session::*;
use exact_scene::{DocumentTitle, Item, Node, Producer, Reorder, Revision, Tables};
use std::{ffi::c_void, ptr, slice};

unsafe extern "C" fn visit(_: *mut c_void, row: *const ExactReorderRow, p: *const u8, n: usize) {
    let row = &*row;
    println!("{} {} {} {} {:?}", row.node, row.id_len, row.row_y.to_bits(),
             row.row_height.to_bits(), slice::from_raw_parts(p, n));
}

fn main() {
    let mut t = Tables { roots: vec![1], ..Default::default() };
    for (node, children) in [(1,vec![3,2]), (2,vec![4]), (3,vec![]), (4,vec![])] {
        let flags = if node==2 {exact_scene::flag::AUTHOREDINERT} else {0};
        t.items.push(Item {
            node: Node { node, flags, generation:1, x:0.25, y:0.75, width:15., height:19., ..Default::default() },
            children,
        });
        t.sides.titles.insert(node.into(),(DocumentTitle::new(node),node.to_string()));
    }
    t.sides.reorders.insert(1,(Reorder {node:1, id_len:4, first_y:67.5, ..Default::default()},"listboard".into()));
    let r=Producer::new(42,7).unwrap().walked(t).unwrap().unwrap();
    let rev=ptr::from_ref::<Revision>(&r).cast();
    unsafe {
        let held=exact_snapshot_create();
        let mut counts=[0;2];
        assert!(exact_snapshot_apply_measured(held,rev,counts.as_mut_ptr()));
        let mut n=0;
        println!("{}",exact_snapshot_inert(held,2));
        let order=exact_snapshot_order(held,&mut n);
        println!("{counts:?} {:?}",slice::from_raw_parts(order,n));
        let title=exact_snapshot_title(held,&mut n);
        assert!(!title.is_null());
        println!("{:?}",slice::from_raw_parts(title,n));
        let changed=exact_snapshot_grid_update(held,rev,2.,ptr::null(),0,&mut n);
        println!("{:?}",slice::from_raw_parts(changed,n));
        let rect=std::mem::transmute::<[f64;4],ExactPixelRect>([0.3,1.2,1.75,3.85]);
        let answer=exact_snapshot_pixel_rect(held,3,rect);
        println!("{:?}",std::mem::transmute::<ExactPixelRect,[f64;4]>(answer).map(f64::to_bits));
        exact_snapshot_visit_reorders(held,ptr::null_mut(),Some(visit));
        let wrong=exact_revision_wrong_base(rev);
        println!("{}",(*exact_revision_header(wrong)).base);
        exact_revision_release(wrong);
        exact_snapshot_free(held);
    }
}
