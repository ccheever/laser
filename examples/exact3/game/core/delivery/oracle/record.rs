#![allow(dead_code, unused_imports)]
use exact_game_core::*;
#[path = "cues.rs"]
mod cues;

fn main() {
    println!("pub fn test_gc_delivery_names() -> bool:");
    for (i, kind) in [cues::RANG, cues::ECHOED, CueKind::named(""), CueKind::named("鐘\0🎵")]
        .into_iter().enumerate()
    {
        let bytes: String = kind.name.bytes().map(|b| format!("\\x{b:02x}")).collect();
        println!("\tlet k{i}=gc_cue_kind_named(b\"{bytes}\")");
        println!("\tif k{i}.valid!=1 or k{i}.id!={}: return false", kind.id);
    }
    println!("\tlet bad=gc_cue_kind_named(b\"abc\\xff\")");
    println!("\treturn bad.valid==0 and bad.id==0");
}
