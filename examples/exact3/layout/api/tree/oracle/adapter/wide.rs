include!("tree.rs");
fn main(){
    let walk=[1,1,0,0,0];
    for n in [u32::MAX as usize, 1usize<<32, (1usize<<32)+1] {
        assert!(la_box_children_has_raw_text(&walk,n.try_into().unwrap()).unwrap());
        println!("{n} ok");
    }
}
