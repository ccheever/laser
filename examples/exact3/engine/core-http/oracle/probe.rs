#[path = "../../core/tests/support/interim_plan.rs"]
mod interim_plan;
use exact_core::{
    codec::{FieldDesc, TypeDesc, WireKind},
    keyed::{KeyedCollection, RowBinding, RowSchema},
    CoreSession,
};
use exact_core_http::{http_probe, StreamingJsonDecoder};
use std::{hint::black_box, process::ExitCode};
fn main() -> ExitCode {
    let mut state = [0; 13];
    let mut bytes = [0; 32];
    let mut reply = 0;
    let mut session = None;
    let mut root = None;
    let mut old = None;
    static FIELDS: std::sync::OnceLock<[FieldDesc; 1]> = std::sync::OnceLock::new();
    loop {
        let cmd = http_probe(reply, &mut state, &mut bytes).unwrap();
        reply = match cmd {
            10 => {
                let mut s = CoreSession::new(state[1].into());
                let ok = s
                    .boot_plan(black_box(interim_plan::INTERIM_TEXT_PLAN))
                    .is_ok();
                session = Some(s);
                ok
            }
            11 => black_box(session.as_mut().unwrap().take_revision()).is_some(),
            12 => {
                root = session
                    .as_ref()
                    .unwrap()
                    .reader()
                    .node_at(state[2] as _)
                    .map(|node| node.id);
                root.is_some()
            }
            13 => {
                let wire_kind = match state[6] {
                    5 => WireKind::Utf8,
                    _ => return ExitCode::FAILURE,
                };
                let desc = FieldDesc {
                    id: state[5] as _,
                    wire_kind,
                    offset: state[8] as _,
                    max_len: state[7],
                };
                let f = FIELDS.get_or_init(|| [desc]);
                let schema = RowSchema {
                    desc: TypeDesc {
                        tag: state[3] as _,
                        version: state[4] as _,
                        fields: f,
                    },
                    key_field: state[9] as _,
                };
                old = KeyedCollection::empty(
                    state[1].into(),
                    root.unwrap(),
                    schema,
                    RowBinding::text(state[9] as _),
                )
                .ok();
                old.is_some()
            }
            14 => {
                let mid = state[10] as usize;
                let names = [std::str::from_utf8(&bytes[..mid]).unwrap()];
                let decoder = StreamingJsonDecoder::new(&names, state[12] as usize);
                let raw = black_box(&bytes[mid..state[11] as usize]);
                black_box(decoder.decode_stream(raw.iter().copied(), old.as_ref().unwrap())).is_ok()
            }
            1 => return ExitCode::SUCCESS,
            _ => return ExitCode::FAILURE,
        } as u32
    }
}
