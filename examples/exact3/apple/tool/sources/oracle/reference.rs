#![allow(dead_code)]
include!("images.in");
include!("vectors.in");
include!("fixtures.in");
include!("catalogue.in");
fn main() {
    for flags in 0u8..64 {
        let [a,v,n,t,i,g] = [1,2,4,8,16,32].map(|b| flags & b != 0);
        let pair = exact_apple_tool::build::scene_headers(a,v,n,t,i,g);
        let mut slots = CATALOGUE.iter().enumerate().filter(|(_,p)| **p == pair);
        let index = slots.next().unwrap().0;
        assert!(slots.next().is_none(), "indistinguishable header pairs");
        println!("scene {flags} {index}");
    }
    image_cases();
    controls();
    declarations();
    path_cases();
    vector_provider::record();
}
