use exact_game_web_sounding::*;
fn main(){
    let b=sounds().encode();
    assert_eq!(b.len(),1190);
    assert_eq!(exact_game_core::data::fnv1a(&b),16516090279201577298);
}
