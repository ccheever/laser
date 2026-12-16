include!("tree.rs");
fn main(){
    let mut cases=0;
    for raw in [0,1] {
        let walk=[raw,1,0,0,0];
        for n in [0,1,u32::MAX as u64,1<<32,(1<<32)+1,u64::MAX] {
            let mut data=[0;80];
            data[32]=n;
            let mut dst=[0;14];
            la_tree_project_node(0,&data,&mut dst).unwrap();
            assert_eq!(dst[10],n);
            assert_eq!(dst[4],u64::from(n!=0));
            assert_eq!(la_box_children_has_raw_text(&walk,dst[10]).unwrap(),raw!=0 && n!=0);
            cases+=1;
        }
    }
    println!("{cases}");
}
