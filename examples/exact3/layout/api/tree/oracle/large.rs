include!("tree.rs");
fn main() {
    for s in include_str!("answers.txt").lines().filter(|x|x.starts_with("order ")) {
        let v:Vec<_>=s.split_whitespace().collect();
        let n:usize=v[1].parse().unwrap();
        let mut slots=vec![0;24+(n+1)*56];
        let mut data=vec![0;n*6+64];
        assert_eq!(la_tree_order_trace(&mut slots,&mut data,u32::try_from(n).unwrap()).unwrap(),v[2].parse::<u64>().unwrap());
    }
}
