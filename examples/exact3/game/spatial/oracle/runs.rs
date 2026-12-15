#[allow(dead_code)]
mod k {include!(env!("MEMBER_ABI"));}
fn main(){
    for name in ["masks_grow_and_recycle","edits_name_only_run_occupancy_changes","seeded_linear_growth_is_refused","set_growth_is_counted_and_amortized"] {
        let data=std::fs::read(format!("{name}.bin")).unwrap();
        let n:u32=data.chunks_exact(72).map(|part|u32::from_le_bytes(part[..4].try_into().unwrap())).sum();
        assert_eq!(k::game_space_run_trace(&data,name.starts_with("seeded"),false).unwrap(),0,"{name}");
        println!("{name} matched {n} edits");
    }
}
