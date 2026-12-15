#![allow(dead_code, unused_imports)]
mod abi;
mod ct;
pub mod definition;
mod effect;
mod fields;
mod history;
mod look;
extern crate self as exact_game_fx;
#[doc(hidden)]
pub mod text_abi { pub use crate::abi::{fx_compact,fx_text}; }
#[path = "minify.rs"]
pub mod runtime_text;
#[path = "constant_text.rs"]
pub mod minify;
mod refusal;
mod store;
pub use effect::*;
pub use exact_game_asset::Picture;
pub use exact_game_core::{Curve, Tick};
pub use history::*;
pub use look::*;
pub const WGSL: &str = include_str!("full.wgsl");
pub const LOCAL_WGSL: &str = include_str!("local.wgsl");
pub const REGION_VERTEX: &str = include_str!("vertex.wgsl");
pub const REGION_PICTURE: &str = include_str!("picture.wgsl");

/// Invalid constant content is refused before a producer exists.
/// ```compile_fail
/// exact_game_fx::effects! { hz: 60; pub INVALID = exact_game_fx::Effect::burst(1).life(0); }
/// ```
#[doc(hidden)]
pub struct CheckedConstants;
