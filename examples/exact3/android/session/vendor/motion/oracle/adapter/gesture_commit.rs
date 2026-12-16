//! Map the K commit wire format and issue its ordered engine requests.
use laser_motion as k;
// DECLARATIONS
// ROWS
fn payload(mut write: impl FnMut(&mut [u8]) -> k::NumWrite) -> String {
    let size = write(&mut []);
    let mut bytes = vec![0; usize::try_from(size.needed).unwrap()];
    let n = write(&mut bytes);
    assert_eq!(n.status, 0);
    assert_eq!(n.end as usize, bytes.len());
    String::from_utf8(bytes).unwrap()
}
impl CommitRow<'_> {
    fn render(&self, commit: bool) -> String {
        let write = if commit {
            k::motion_gesture_commit_format_payload
        } else {
            k::motion_gesture_commit_kind_format_payload
        };
        let [item, before, from, to] = self.strings.map(str::as_bytes);
        payload(|dst| {
            write(
                self.tag,
                &self.values,
                item,
                before,
                from,
                to,
                self.has_before,
                dst,
            )
            .unwrap()
        })
    }
    fn valid(&self, commit: bool) -> bool {
        let check = if commit {
            k::motion_gesture_commit_is_valid
        } else {
            k::motion_gesture_commit_kind_is_valid
        };
        let [item, before, from, to] = self.strings.map(str::as_bytes);
        check(
            self.tag,
            &self.values,
            item,
            before,
            from,
            to,
            self.has_before,
        )
        .unwrap()
    }
}
impl GestureCommit {
    /// Native event ID.
    pub fn wire_id(&self) -> u32 {
        k::motion_gesture_commit_wire_id(CommitRow::new(&self.kind).tag).unwrap()
    }
    /// Encode the native payload.
    pub fn format_payload(&self) -> String {
        CommitRow::new(&self.kind).render(true)
    }
    /// Whether the payload can be published.
    pub fn is_valid(&self) -> bool {
        CommitRow::new(&self.kind).valid(true)
    }
}
impl GestureCommitKind {
    /// Native event ID for this kind.
    pub fn wire_id(&self) -> u32 {
        k::motion_gesture_commit_kind_wire_id(CommitRow::new(self).tag).unwrap()
    }
    /// Encode this payload.
    pub fn format_payload(&self) -> String {
        CommitRow::new(self).render(false)
    }
    /// Validate all fields.
    pub fn is_valid(&self) -> bool {
        CommitRow::new(self).valid(false)
    }
}
/// Encode the four reorder fields, preserving a missing before key.
pub fn format_reorder_drop_payload(
    item: &str,
    before: Option<&str>,
    from: &str,
    to: &str,
) -> String {
    payload(|dst| {
        k::motion_gesture_commit_format_reorder_drop_payload(
            item.as_bytes(),
            before.unwrap_or_default().as_bytes(),
            from.as_bytes(),
            to.as_bytes(),
            before.is_some(),
            dst,
        )
        .unwrap()
    })
}
pub(crate) fn apply_recognizer_event(
    pid: super::ProgramId,
    node: u64,
    active: &mut Option<crate::HoldToken>,
    ev: super::GestureEvent,
    now: f64,
    engine: &mut crate::Engine,
    out: &mut Vec<super::GestureProgramEvent>,
) -> Result<(), super::GestureError> {
    use super::{
        GesturePayload, GestureProgramEvent as Event, HapticCue, HapticKind,
    };
    use crate::{Change, HoldEnd, Property, Value};
    let (payload, taps, xy, velocity) = match ev.payload {
        GesturePayload::Tap { taps, .. } => (0, taps as u32, [0.; 2], [0.; 2]),
        GesturePayload::LongPress { .. } => (1, 0, [0.; 2], [0.; 2]),
        GesturePayload::Pan {
            translation,
            velocity,
            ..
        } => (2, 0, translation, velocity),
        _ => (3, 0, [0.; 2], [0.; 2]),
    };
    let property = Property::Translate;
    let phase = ev.kind as u32;
    let v = k::motion_commit_velocity(payload, phase, velocity[0], velocity[1]).unwrap();
    let presentation = Value::new(xy[0], xy[1]);
    let mut commands = k::motion_commit_actions(
        payload,
        phase,
        taps,
        engine.value(node, property).is_some(),
        active.is_some(),
    )
    .unwrap();
    while commands != 0 {
        match commands & 255 {
            1 => out.push(Event::Commit(GestureCommit {
                node,
                kind: GestureCommitKind::DoubleTap,
            })),
            2 => out.push(Event::Commit(GestureCommit {
                node,
                kind: GestureCommitKind::LongPress,
            })),
            3 => out.push(Event::Haptic(HapticCue {
                node,
                kind: HapticKind::ImpactMedium,
            })),
            4 => {
                let _ = engine.advance(now);
            }
            5 => {
                let _ = engine.observe(Change {
                    node,
                    property,
                    value: Value::ZERO,
                    velocity: None,
                });
            }
            6 => match engine.begin_hold(node, property, now, None) {
                Ok(Some(start)) => *active = Some(start.token),
                _ => break,
            },
            7 => {
                let _ = engine.update_hold(active.unwrap(), now, presentation);
            }
            8 | 13 => {
                let committed = (commands & 255) == 13;
                out.push(Event::Lifecycle {
                    program_id: pid,
                    node,
                    property,
                    kind: ev.kind,
                    committed_target: committed.then_some(Value::ZERO),
                    committed,
                    velocity: [v.x, v.y],
                });
            }
            9 => out.push(Event::Present {
                program_id: pid,
                node,
                property,
                value: presentation,
            }),
            10 => {
                let _ = engine.end_hold_with_fallback(
                    active.take().unwrap(),
                    now,
                    HoldEnd::Release {
                        velocity: Value::new(v.x, v.y),
                    },
                    Some(crate::SpringConfig::default()),
                );
            }
            11 => {
                let _ = engine.end_hold(active.take().unwrap(), now, HoldEnd::Cancel);
            }
            12 => out.push(Event::Commit(GestureCommit {
                node,
                kind: GestureCommitKind::PanRelease { vx: v.x, vy: v.y },
            })),
            _ => unreachable!(),
        }
        commands >>= 8;
    }
    Ok(())
}
