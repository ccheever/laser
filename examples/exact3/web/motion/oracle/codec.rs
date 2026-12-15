#[path = "adapter/events.rs"]
mod events;
use exact_motion::{gesture::*, Property, Value};
use exact_web_motion::codec::*;
fn emit(input: &[u64], output: &[u64]) {
    for (i, v) in [input.len() as u64, output.len() as u64]
        .iter()
        .chain(input)
        .chain(output)
        .enumerate()
    {
        if i > 0 {
            print!(" ")
        }
        print!("{v:x}")
    }
    println!()
}
fn encode(ev: &[GestureProgramEvent]) {
    let mut out = vec![1.];
    encode_program_events(ev, &mut out);
    let mut a = vec![90];
    a.extend(events::rows(ev));
    let mut b = vec![status_bitmask(ev) as u64];
    b.extend(out.iter().map(|v| v.to_bits()));
    emit(&a, &b)
}
fn main() {
    for x in [
        vec![],
        vec![11., 10.],
        vec![1., f64::NAN],
        vec![42.; 64],
        vec![1.; 65],
        vec![0., -1.],
    ] {
        let mut a = vec![91];
        a.extend(x.iter().map(|v: &f64| v.to_bits()));
        let mut b = vec![];
        if let Some(y) = decode_hit_chain(&x) {
            b.push(1);
            b.extend(y)
        }
        emit(&a, &b)
    }
    for i in (0..=64).chain([u32::MAX]) {
        let p = property_from_u32(i);
        emit(
            &[92, i as u64],
            &[
                p.map_or(u32::MAX, |q| q as _) as _,
                property_to_f64(p.unwrap_or(Property::R)).to_bits(),
                commit_direction_from_u32(i).map_or(u32::MAX, |d| d as _) as _,
                pointer_phase_from_u32(i).map_or(u32::MAX, |ph| ph as _) as _,
                touch_action_to_u32(TouchAction::from_bits(i as _)) as _,
            ],
        );
    }
    use GestureCommitKind::*;
    use GestureProgramEvent::*;
    let life = |kind, t: Option<Value>| Lifecycle {
        program_id: ProgramId(7),
        node: 12,
        property: Property::Translate,
        kind,
        committed_target: t,
        committed: t.is_some(),
        velocity: [0., 420.],
    };
    let cue = |kind| Haptic(HapticCue { node: 12, kind });
    encode(&[]);
    encode(&[
        life(GestureEventKind::Ended, Some(Value::new(0., 300.))),
        Present {
            program_id: ProgramId(7),
            node: 12,
            property: Property::Translate,
            value: Value::new(15., 80.),
        },
        cue(HapticKind::Commit),
    ]);
    for k in [
        GestureEventKind::Began,
        GestureEventKind::Changed,
        GestureEventKind::Ended,
        GestureEventKind::Cancelled,
    ] {
        encode(&[life(k, None)])
    }
    for k in [
        HapticKind::Selection,
        HapticKind::ImpactLight,
        HapticKind::ImpactMedium,
        HapticKind::Commit,
    ] {
        encode(&[cue(k)])
    }
    encode(&[Present {
        program_id: ProgramId(u32::MAX),
        node: u64::MAX,
        property: Property::R,
        value: Value::new(f64::from_bits(0xfff8000000000032), -0.),
    }]);
    for kind in [
        SwipeRight,
        SwipeLeft,
        DetentRelease {
            target: 2.,
            velocity: 3.,
        },
        HeightRelease {
            height: 4.,
            velocity: 5.,
        },
        TransformRelease {
            x: 1.,
            y: 2.,
            scale: 3.,
            vx: 4.,
            vy: 5.,
            vscale: 6.,
        },
        DoubleTap,
        LongPress,
        PanRelease { vx: -4., vy: 8. },
        ReorderDrop(Box::new(ReorderDropCommit {
            item_key: String::new(),
            before_key: None,
            from_list_id: String::new(),
            to_list_id: String::new(),
        })),
    ] {
        encode(&[Commit(GestureCommit { node: 123, kind })])
    }
}
