mod generate;
mod markdown_limits;
use k as fields_bindings;
include!(env!("CE_MARKDOWN"));
extern crate exact_core_engine;
include!("carried.rs");
include!("publication.rs");
include!("sites.rs");
use exact_core::scene_delta::columns::{link, Set, Value};
use exact_core_plan::vocab::PropId;
use std::{hint::black_box, time::Instant};

mod k {
    include!(env!("CE_BINDINGS"));
}
include!("adapter/video.rs");
include!("adapter/zero.rs");
include!("adapter/sort.rs");
mod paged {
    use super::k as fields_k;
    include!("adapter/wide.rs");
    pub(super) fn read(bytes: &[u8],plan: &[u8]) -> Result<fields_wide::Index, u32> {
        fields_wide::Index::read(bytes,plan,64)
    }
}
mod original {
    include!(env!("CE_ORIGINAL"));
    pub fn flags(s: &dyn super::Set, bundled: bool) -> u32 {
        video_flags(s, bundled)
    }
}

fn video_flags(set: &dyn Set, bundled: bool) -> u32 {
    let answer = original::flags(set, bundled);
    println!("video\t{}\t{bundled}\t{answer}", video_columns(set));
    answer
}
mod test_inputs {
    include!(env!("CE_CASES"));
    pub fn run() {
        video_controls_do_not_change_playback_or_source_flags()
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("zeros") {
        println!("{} {}", fields_zero::range(), fields_zero::grid());
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("limits") {
        println!("{}", markdown_limits::compare(fields::markdown_text, adapted));
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("generate") {
        return generate::run(std::env::args().nth(2).unwrap().parse().unwrap());
    }
    let bench = std::env::args().nth(1).is_some();
    if !bench {
        test_inputs::run();
        sites();
        publication();
        carried();
        side_vectors();
    }
    let ids = [
        PropId::Paused,
        PropId::Autoplay,
        PropId::Loop,
        PropId::Muted,
        PropId::Playsinline,
        PropId::Controls,
    ];
    let mut inputs = Vec::new();
    let write = link(|_, _| unreachable!()).write;
    let mut seed = 0xa315u32;
    for i in 0..128 {
        let mut set = None;
        for (j, id) in ids.iter().enumerate() {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let value = match seed >> 30 {
                0 if j != 5 => None,
                1 => Some(Value::Int(0)),
                n => Some(Value::Bool(n == 3)),
            };
            write(&mut set, *id as u16, value.as_ref()).unwrap();
        }
        let set = set.unwrap();
        if !bench {
            video_flags(&*set, i % 2 == 0);
        }
        inputs.push((set, i % 2 == 0));
    }
    if bench {
        for pair in 0..8 {
            let mut samples = [0; 2];
            let mut totals = [0; 2];
            for pass in 0..2 {
                let arm = (pass + pair) % 2;
                let start = Instant::now();
                for _ in 0..1000 {
                    for (s, b) in black_box(&inputs) {
                        totals[arm] += if arm == 0 {
                            original::flags(&**s, *b)
                        } else {
                            k::ce_fields_video_flags(video_columns(&**s), *b).unwrap()
                        };
                    }
                }
                samples[arm] = start.elapsed().as_nanos();
            }
            assert_eq!(totals[0], totals[1]);
            println!(
                "video_flags\t128000\t{pair}\t{}\t{}\t{}",
                samples[0], samples[1], totals[0]
            );
        }
    }
}
