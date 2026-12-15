// Standalone bridge for Rust declarations. Cargo builds the game and
// runs rustdoc normally, without feature gates.
#![allow(internal_features)]
#![feature(core_intrinsics, const_eval_select)]
#[allow(dead_code, unused_imports)]
mod gc {
    include!(env!("GC_ABI"));
}

const fn declaration(name: &'static str) -> u64 {
    exact_game_data::fnv1a(name.as_bytes())
}

fn runtime(name: &'static str) -> u64 {
    let kind = gc::gc_cue_kind_named(name.as_bytes()).unwrap();
    assert_eq!(kind.valid, 1);
    kind.id
}

pub const fn named(name: &'static str) -> u64 {
    core::intrinsics::const_eval_select((name,), declaration, runtime)
}
