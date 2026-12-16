// One driver compiled against both APIs. Each arm returns a public result,
// including the observable state after commands that return only ().
#![allow(dead_code, unused_imports)]
extern crate pt;
include!(concat!(env!("WORK"), "/pixel.rs"));
use exact_game_core::{Entity, Outbound, Player, PointerPhase, Tick};

#[derive(Clone, Default)]
struct Witness(bool);

fn target() -> Owner {
    Owner::Entity(Entity {
        index: 3,
        generation: 1,
    })
}

fn recording(action: &str, ticks: u64) -> Vec<u8> {
    let mut s =
        PlaytestSession::<CounterGame, _>::new(CounterArgs::default(), 7, id_v1(), CounterAdapter)
            .unwrap();
    s.press(Player(0), action).unwrap();
    s.step(ticks).unwrap();
    s.export_capsule_bytes().unwrap()
}

macro_rules! driver {
    ($lib:ident, $run:ident) => {
        impl $lib::PlaytestAdapter<CounterGame> for Witness {
            fn observe_facts(&self, _: &Read<'_>, out: &mut OrderedMap<String, $lib::FactValue>) {
                out.insert("a".into(), $lib::FactValue::Int(1));
                out.insert("b".into(), $lib::FactValue::Int(2));
            }
            fn tick_events(
                &mut self,
                _: &Read<'_>,
                _: Tick,
                _: &[Outbound],
                out: &mut Vec<String>,
            ) {
                out.push("ping".into());
            }
            fn build_id_scene(
                &self,
                read: &Read<'_>,
                v: ViewId,
            ) -> Option<(IdScene, ProducerIdTable)> {
                CounterAdapter.build_id_scene(read, v)
            }
        }
        impl $lib::LookProvider for Witness {
            fn on_reset(&mut self, _: &mut Sim, _: &Settings) {
                self.0 = true;
            }
            fn on_sync(&mut self, _: &mut Sim, _: &Settings) {}
            fn snapshot(&self, _: &Sim, _: ViewId) -> Option<$lib::LookSnapshot> {
                self.0.then(|| $lib::LookSnapshot {
                    rejected: Default::default(),
                    view_size_px: [80, 80],
                    view_scale: 1.,
                    seen: (0..2)
                        .map(|i| $lib::LookSummary {
                            owner: Owner::Entity(Entity {
                                index: 3 + i,
                                generation: 1,
                            }),
                            rect_px: [10. + i as f32, 10., 30., 30.],
                            depth: 0.,
                            overlay: false,
                            visible_pixels: None,
                            visible_point_px: None,
                            occluded_by: vec![],
                        })
                        .collect(),
                })
            }
        }
        fn $run(entry: &str) -> String {
            use $lib::{handle_json_line as line, LookFilter, ObserveMask as M};
            let mut s = $lib::PlaytestSession::<CounterGame, _>::new(
                CounterArgs::default(),
                7,
                id_v1(),
                Witness::default(),
            )
            .unwrap()
            .with_look_provider(Box::new(Witness::default()));
            let p = Player(0);
            let v = ViewId(0);
            let filter = LookFilter::default();
            match entry {
                "base_encode64" => $lib::base64_encode(b"abc"),
                "pt_decode64" | "pt_compact64" => format!("{:?}", $lib::base64_decode(" YWJj ")),
                "pt_report" => format!("{:?}", $lib::base64_decode("a")),
                "pt_line" | "pt_io" => {
                    let mut out = vec![];
                    $lib::run_stdio_jsonl(
                        &mut s,
                        Cursor::new(b"{\"op\":\"step\",\"ticks\":1}\n"),
                        &mut out,
                    )
                    .unwrap();
                    String::from_utf8(out).unwrap()
                }
                "pt_owners" | "pt_target" | "pt_timed" | "pt_sync" => {
                    format!("{:?}", s.click_owner(p, &target(), v, 1))
                }
                "pt_owners.group" | "pt_filter_args" | "pt_filter" => {
                    line(&mut s, r#"{"op":"observe","mask":["looks"]}"#)
                }
                "pt_point_detail" => format!(
                    "{:?}",
                    s.pointer(p, v, PointerPhase::Down, 1., 2., [3, 4], 0.)
                ),
                "pt_contacts" | "pt_pointer_commit" => {
                    s.pointer(p, v, PointerPhase::Down, 1., 2., [3, 4], 1.)
                        .unwrap();
                    format!("{:?}", s.observe(M::STATE, &filter, v).active_pointers)
                }
                "pt_lease" | "pt_submit" => {
                    let result = s.press_leased(p, "boost", Some("lane"));
                    format!("{result:?} {:?}", s.active_gesture(p))
                }
                "pt_id_detail" => format!("{:?}", s.press_leased(p, "boost", Some(""))),
                "pt_actions" => {
                    s.press(p, "a").unwrap();
                    s.press(p, "b").unwrap();
                    s.step(1).unwrap();
                    format!("{:?}", s.observe(M::STATE, &filter, v).held_actions)
                }
                "pt_save" | "pt_names" => {
                    s.save_checkpoint("north").unwrap();
                    format!("{:?}", s.observe(M::STATE, &filter, v).checkpoints)
                }
                "pt_open" => {
                    s.save_checkpoint("north").unwrap();
                    s.restore_checkpoint("north").unwrap();
                    format!("{:?}", s.observe(M::STATE, &filter, v).total_ticks_run)
                }
                "pt_limit" => format!("{:?}", s.set_max_step_budget(20)),
                "pt_check_nodes" => format!("{:?}", $lib::StopOn::Ticks(0).validate(10)),
                "pt_advance" | "pt_elapsed" | "pt_budget" => {
                    format!("{:?}", s.step(2).map(|a| (a.ticks_run, a.stopped_by)))
                }
                "pt_session" | "pt_plan_channels" | "pt_enqueue" | "pt_drain" => {
                    s.step(1).unwrap();
                    let o = s.observe(M::EVENTS, &filter, v);
                    format!("{} {:?}", o.total_ticks_run, o.events)
                }
                "pt_observe" => format!(
                    "{:?}",
                    s.observe(M::FACTS_DELTA, &filter, v)
                        .facts_delta
                        .unwrap()
                        .added
                ),
                "pt_gesture" | "pt_schedule" | "pt_wire" | "pt_drive" | "pt_admit"
                | "pt_input_request" | "pt_unhex" => {
                    match entry {
                        "pt_gesture" => s
                            .pointer(p, v, PointerPhase::Down, 1., 2., [3, 4], 1.)
                            .unwrap(),
                        "pt_input_request" => {
                            line(&mut s, r#"{"op":"input","kind":"press","action":"boost"}"#);
                        }
                        "pt_unhex" => {
                            line(
                                &mut s,
                                r#"{"op":"input","kind":"message","topic":"a","payload_hex":"12"}"#,
                            );
                        }
                        _ => s.press(p, "boost").unwrap(),
                    }
                    format!("{:?}", s.export_drive_bytes())
                }
                "pt_held" | "pt_reload" | "pt_parity" | "pt_identity_changed" => {
                    let data = s.save_bytes();
                    let other = Sim::new::<CounterGame>(CounterArgs::default(), 7, id_v2())
                        .unwrap()
                        .save();
                    let save = if entry == "pt_identity_changed" {
                        &other
                    } else {
                        &data
                    };
                    format!(
                        "{:?}",
                        s.verify_held_save(save, 1, &[], Some(&data)).map(|r| (
                            r.outcome,
                            r.end_tick,
                            r.identity_changed,
                            r.world_hash_matched
                        ))
                    )
                }
                "pt_record" => {
                    s.step(2).unwrap();
                    format!("{:?}", s.export_capsule_bytes().map(|bytes| bytes.len()))
                }
                "pt_capsule" | "pt_replay" => format!(
                    "{:?}",
                    s.replay_capsule_bytes(&recording("boost", 2))
                        .map(|r| r.end_tick)
                ),
                "gr_search" | "gr_answer" | "gr_search_at" | "gr_refusal" | "pt_frames" => {
                    let ticks = if entry == "gr_refusal" { 2 } else { 1 };
                    format!(
                        "{:?}",
                        s.compare_capsule_bytes(&recording("left", 1), &recording("right", ticks))
                            .map(|r| r.detail)
                    )
                }
                "pt_pick"
                | "idp_index"
                | "idp_pick"
                | "idp_size"
                | "idp_validate"
                | "idp_rasterize_geometry_id" => {
                    format!("{:?}", s.pick_pixel(12, 8, v).map(|r| r.id))
                }
                "pt_bad" => line(&mut s, "{"),
                "pt_quote" | "pt_default_phase" | "pt_message" | "pt_name" => {
                    line(&mut s, r#"{"op":"step","ticks":0}"#)
                }
                "pt_input_detail" => line(&mut s, r#"{"op":"input","kind":"press"}"#),
                "pt_flick_detail" => line(&mut s, r#"{"op":"input","kind":"flick","from":[0,0]}"#),
                "pt_batch_open" | "pt_batch_turn" => {
                    line(&mut s, r#"{"op":"batch","steps":[{"op":"bad"}]}"#)
                }
                "pt_changed_command" => line(
                    &mut s,
                    r#"{"op":"batch","steps":[{"op":"step","ticks":1},{"op":"bad"}]}"#,
                ),
                "pt_destructive" => line(
                    &mut s,
                    r#"{"op":"batch","steps":[{"op":"observe","mask":["events"]},{"op":"bad"}]}"#,
                ),
                "pt_children" => line(
                    &mut s,
                    r#"{"op":"run_until","stop":{"any":[{"ticks":1},{"ticks":2}]}}"#,
                ),
                "pt_uint" | "pt_predicate" => line(
                    &mut s,
                    r#"{"op":"run_until","stop":{"ticks":2},"max_ticks":4}"#,
                ),
                "pt_mask" => line(&mut s, r#"{"op":"observe","mask":["facts"]}"#),
                "pt_inline" | "pt_operands" => {
                    line(&mut s, r#"{"op":"step","ticks":1,"observe":["facts"]}"#)
                }
                "pt_parse" | "pt_dispatch" | "pt_read" | "pt_accept_line" | "pt_envelope"
                | "pt_render" | "pt_find" => {
                    line(&mut s, r#"{"op":"step","id":"hello","ticks":1}"#)
                }
                _ => panic!("missing public probe for {entry}"),
            }
        }
    };
}
driver!(exact_game_playtest, stock);
driver!(ported, mixed);

fn main() {
    let key = std::env::args().nth(1).unwrap();
    let expected = stock(&key);
    let observed = mixed(&key);
    // Seed a stock answer after the complete checked mixed call.
    let answer = if std::env::var_os("PT_DISCARD").is_some() {
        &expected
    } else {
        &observed
    };
    println!("{expected:?}");
    println!("{answer:?}");
}
