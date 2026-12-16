//! Serialize identical enum payloads with the original derives and the
//! installed adapter. Include flattened zeroes and every omission mask.
use serde::Serialize;
mod reference {
    use super::*;
    include!(env!("REASON_SOURCE"));
}
mod installed {
    use super::*;
    use crate::ffi as k;
    include!(env!("REASON_INSTALLED"));
}
pub fn reason(i: usize, s: &str) {
    let choice = i / 15;
    let node = [u32::MAX, 0, 1, (i as u32).wrapping_mul(0x502a691d)][choice % 4];
    let text = ["", "path", "x\"\\\n文", "\0🚲"][choice % 4];
    macro_rules! payload {
        ($ns:ident) => {{
            use $ns::{NodeLocation, Reason::*, SlotReason};
            let location = NodeLocation {
                node,
                file: (choice & 1 != 0).then(|| s.to_string()),
                line: (choice & 2 != 0).then_some(node),
                column: (choice & 4 != 0).then_some(!node),
            };
            match i % 15 {
                0 => Resource { resource: s.into() },
                1 => Mutation { mutation: s.into() },
                2 => Slot {
                    slot: s.into(),
                    why: if choice & 1 != 0 {
                        SlotReason::Persist
                    } else {
                        SlotReason::Owner
                    },
                },
                3 => Timer {
                    task: (choice & 1 != 0).then(|| s.into()),
                },
                4 => PendingRequest {
                    resource: (choice & 1 != 0).then(|| s.into()),
                },
                5 => StateBinding {
                    location,
                    slot: s.into(),
                },
                6 => UrlInputBinding {
                    location,
                    input: text,
                },
                7 => Handler {
                    location,
                    action: s.into(),
                },
                8 => LinkEffect {
                    target: s.into(),
                    effect: if choice & 1 != 0 {
                        $ns::LinkEffect::Command
                    } else {
                        $ns::LinkEffect::Request
                    },
                },
                9 => LinkSlotWrite {
                    target: s.into(),
                    slot: format!("{text}{s}"),
                },
                10 => LinkFailed { target: s.into() },
                11 => BootFailed,
                12 => UnmappedNode,
                13 => MissingOwner { node },
                _ => Unproved { why: text },
            }
        }};
    }
    let expected = payload!(reference);
    let actual = payload!(installed);
    assert_eq!(
        actual.wire(16 << 20),
        serde_json::to_vec(&expected).unwrap(),
        "{i}: {expected:?}"
    );
    if i < 2048 {
        assert_eq!(
            actual.wire(4),
            serde_json::to_vec(&expected).unwrap(),
            "{i}: {expected:?}"
        );
        assert_eq!(
            serde_json::to_value(&actual).unwrap(),
            serde_json::to_value(&expected).unwrap()
        );
    }
    if i < 5 {
        let (code, why) = [
            (2, "tab keys helper script"),
            (3, "document helper script"),
            (4, "route draws"),
            (5, "window mode"),
            (7, "scalar publisher kept script"),
        ][i];
        assert_eq!(
            installed::Reason::Settled { code }.wire(4),
            serde_json::to_vec(&reference::Reason::Unproved { why }).unwrap()
        );
    }
}
