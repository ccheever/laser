use exact_game_collide::Part;
include!(concat!(env!("S"), "/cells.rs"));

fn main() {
    let mut seed = 0x37940u32;
    let mut draw = || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); seed as i32 };
    for [x,y] in CELLS.into_iter().chain([[i32::MAX,i32::MAX],[4000000,-4000000]])
        .chain((0..24).map(|_| [draw(),draw()])) {
        let part = Part::cell([x,y]);
        let [a,b]=part.as_cell();
        let xy = ((a as u32 as u64)<<32) | b as u32 as u64;
        println!("co_cell_case(x: {}, y: {}, bits: {}, xy: {})",x as u32,y as u32,part.bits(),xy);
    }
    for i in [0,1,u32::MAX] {
        let p=Part::index(i);
        println!("co_part_as_index(co_part_index({i}))=={}",p.as_index());
    }
}
