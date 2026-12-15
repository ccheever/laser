// Include the unmodified private module and its unit fixture. Only
// non-participating type names from the observer signatures are carriers.
pub struct Renderer;
mod records {pub struct Store; pub type Users=exact_game_core::data::KeyMap<crate::poses::ScopeKey,u32>;}
mod spatial {pub struct Spatial;}
mod order;

mod poses;
mod producer {
    #[derive(Clone,Copy,Eq,PartialEq)]
    pub struct PoseRange {
        pub first:u32, pub owner:u32, pub renderer:u64, pub len:u32, pub generation:u32,
    }
}
mod refusal {
    pub fn pose_generations()->! {panic!("exhausted pose generations")}
}
