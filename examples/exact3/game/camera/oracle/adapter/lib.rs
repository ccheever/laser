#![allow(unexpected_cfgs)]
#[allow(unused_imports)]
mod abi;
mod driver;
mod frame;
mod math;
mod pack;
#[cfg(test)]
mod reframing_tests;
mod refusal;
mod rigs;

pub use exact_game_core::{Rig, RigTick, Shot};
pub use frame::Frame;
pub use math::{look_rotation, safe_rect};
pub use rigs::*;
