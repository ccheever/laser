// DECLARATIONS
use super::program::{scroll_from_tag, unpack_program, PROGRAM_REASONS};
use super::types::unpack_spec;
use laser_motion as k;
// REASONS
pub(crate) fn relation_error(e: u32) -> GestureError {
    match e {
        41..=44 => GestureError::ConflictingRelation(DSL_REASONS[e as usize - 1]),
        1..=45 => GestureError::InvalidSpec(DSL_REASONS[e as usize - 1]),
        101..=132 => GestureError::InvalidSpec(PROGRAM_REASONS[e as usize - 101]),
        201..=214 => GestureError::InvalidSpec(SPEC_REASONS[e as usize - 201]),
        301 => GestureError::CyclicRelation,
        302 => GestureError::DepthExceeded,
        303 => GestureError::RecognizerLimitExceeded,
        305 => GestureError::UnknownGesture,
        _ => unreachable!("invalid DSL ABI status {e}"),
    }
}
/// Parse a gesture declaration.
pub fn parse_gesture_dsl(input: &str) -> Result<GestureDsl, GestureError> {
    let s = input.as_bytes();
    let n = (k::motion_dsl_capacity(s).unwrap() >> 32) as usize;
    let mut cr = vec![0.; 121 * n.min(256)];
    let mut rr = vec![0.; 5 * n];
    let mut meta = [0; 2];
    let status = k::motion_gesture_dsl_parse_gesture_dsl(s, &mut cr, &mut rr, &mut meta).unwrap();
    if status != 0 {
        return Err(relation_error(status));
    }
    let mut clauses = Vec::new();
    let mut data = &cr[..meta[0] as usize];
    while !data.is_empty() {
        match data[0] as u32 {
            0 => {
                let end = 41 + data[39] as usize;
                let next = end + data[40] as usize;
                let p = unpack_program(&data[1..39], data[41..end].to_vec(), &data[end..next]);
                clauses.push(GestureClause::Program(p));
                data = &data[next..];
            }
            1 => {
                clauses.push(GestureClause::Recognizer {
                    spec: unpack_spec(&data[1..10]),
                    scroll: scroll_from_tag(data[10] as usize),
                });
                data = &data[11..];
            }
            _ => unreachable!(),
        }
    }
    let relations = rr[..meta[1] as usize]
        .chunks_exact(5)
        .map(|r| {
            let (a, b) = (r[1] as usize, r[2] as usize);
            match r[0] as u32 {
                0 => DslRelation::Simultaneous(a, b),
                1 => DslRelation::Exclusive {
                    winner: a,
                    loser: b,
                },
                2 => DslRelation::Sequence {
                    first: a,
                    second: b,
                    mode: if r[3] == 0. {
                        SequenceMode::OnFirstBegan
                    } else {
                        SequenceMode::OnFirstEnded { max_gap_s: r[4] }
                    },
                },
                3 => DslRelation::RequireFailure {
                    waiter: a,
                    dependency: b,
                },
                _ => unreachable!(),
            }
        })
        .collect();
    Ok(GestureDsl { clauses, relations })
}
