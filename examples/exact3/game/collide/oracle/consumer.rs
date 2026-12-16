// Compile the private marker from the same pinned source as the oracle.
include!(concat!(env!("S"),"/geometry.rs"));
use exact_game_collide::{Contact, Contacts, Phase, Seed, Placed, Shape, sweep_traced};
fn has(mask:u32,seed:Seed)->bool {mask & (1 << seed as u32)!=0}
mod refusal {pub fn triangles()->! {panic!("unexpected triangle pair")}}
include!("marker.rs");
fn main(){println!("{}",marker_and_wire());}
