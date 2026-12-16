// Expose the pinned parser only to compare the original borrowed and
// owned loans. Never use these rows to supply a K input or select an ID.
#![allow(dead_code)]
use exact_game_core::{CHANCE_ID, Identity, LoadError, data};
use data::{Data, DecodeError, Reader, Shape, Writer};
use std::borrow::Cow;
#[path="lz.rs"]
mod lz;
struct Schema;
include!("parsed_impl.rs");
