#[allow(dead_code)]
mod instrumented;
use instrumented::*;
fn main(){
    // A valid list projection for op 16 requests new native row defaults.
    let mut dst=[0;512];
    assert!(cl_groups_query(16,&[9,0,0,0,9,0,0,0,0],&mut dst).unwrap()>0);
    assert_eq!(cl_grouped_accessory(b"checkmark").unwrap(),2);
    let mut graph=[0;18];
    graph[0]=3;
    graph[1]=17;
    graph[5]=1;
    graph[17]=b'x';
    let mut q=[0;128];
    assert_eq!(cl_styles_fold(&graph,0,&mut q,&mut dst).unwrap(),0);
    assert_eq!(q[6],3);
    assert_eq!(q[7] as u32,1);
    assert_eq!(dst[(q[7]>>32) as usize],b'x');
    let mut flat=[0;128];
    let mut words=[0;512];
    assert_eq!(cl_styles_sides_literal(b"padding",b"1px 2px",false,&mut [0;8],&mut dst).unwrap(),4);
    assert_eq!(cl_styles_sides(b"padding",&[0],&mut flat,&mut words,&mut dst).unwrap(),u64::MAX);
    assert_eq!(cl_styles_computed_list(b"padding",&[],&mut q,&mut flat,&mut words,&mut dst).unwrap(),u64::MAX);
    let mut slots=[0;5];
    let mut other=[0;5];
    assert_eq!(cl_styles_fold_link(&[6,0,0,0,0],b"x",0,1,&mut slots).unwrap(),0);
    assert_eq!(slots[0],1);
    assert_eq!(cl_styles_computed_link(&[7,0,0,0,0],b"x",0,1,&mut other).unwrap(),0);
    assert_eq!(other[0],1);
    assert!(cl_styles_fold_grow(b"x",&slots,&mut [0;9]).unwrap());
}
