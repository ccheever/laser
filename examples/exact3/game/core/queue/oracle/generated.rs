// Differential probe linked with unmodified game/core and the native K ABI.
// The test game accepts exactly the u32 wire format for Arguments.
use exact_game_core::*;
#[allow(unused_imports, dead_code)]
mod k {
    include!(env!("QUEUE_ABI"));
}
struct Empty;
impl Game for Empty {
    type Args = u32;
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(_: &mut World, _: &u32) {}
    fn tick(_: &mut World, _: &Input, _: &u32) {}
}
fn status(answer: Result<(), Refused>) -> u32 {
    match answer {
        Ok(()) => 0,
        Err(Refused::InputBeforeNow { .. }) => 1,
        Err(Refused::PressLimit { .. }) => 2,
        Err(Refused::Arguments(_)) => 3,
        Err(Refused::Content(e)) => e.data.code[1..].parse().unwrap(),
        other => panic!("{other:?}"),
    }
}

fn probe(i: u32, seed: u64) -> bool {
    let n = seed as u32;
    let at = match i % 5 {
        0 => 0,
        1 => u64::MAX,
        _ => seed >> 8,
    };
    let text = match n % 8 {
        0 => String::new(),
        1 => "exact.dev/".into(),
        2 => "exact.dev/\nα".into(),
        3 => "exact.dev".into(),
        4 => "\0\r\n\u{7f}".into(),
        5 => "🦀".into(),
        _ => format!("p{seed}"),
    };
    let payload = seed.to_le_bytes()[..(n % 9) as usize].to_vec();
    let pointer = Pointer {
        position: [n as i32, -1],
        view_size: [n, !n],
        view: n >> 3,
        phase: match n % 4 {
            0 => PointerPhase::Down,
            1 => PointerPhase::Move,
            2 => PointerPhase::Up,
            _ => PointerPhase::Cancel,
        },
        ray: (n & 64 != 0).then_some(Ray {
            origin: [0, 1, 2],
            direction: [n as i32, 0, -1],
        }),
    };
    let prefix = &text.as_bytes()[..text.len().min(10)];
    let reserved_topic = text.starts_with("exact.dev/");
    let code = if reserved_topic { 761 } else { 0 };
    assert_eq!(k::gc_queue_capsule_topic(prefix).unwrap(), code);
    assert_eq!(
        k::gc_queue_request(at, at, 5, true, true, false, prefix).unwrap(),
        code
    );
    let other = if n & 1 == 0 {
        text.as_bytes()
    } else {
        payload.as_slice()
    };
    assert_eq!(
        k::gc_queue_name_part(text.as_bytes(), other).unwrap(),
        text.as_bytes() == other
    );
    let kind = match i % 8 {
        0 => InputKind::Pressed(text.clone()),
        1 => InputKind::Released(text.clone()),
        2 => InputKind::Axis(text.clone(), [f32::from_bits(n), -0.0]),
        3 => InputKind::Pointer(pointer),
        4 => InputKind::Arguments(payload.clone()),
        5 => InputKind::Message(Inbound {
            topic: text.clone(),
            payload: payload.clone(),
        }),
        6 => InputKind::Content {
            resource: seed,
            digest: !seed,
        },
        _ => InputKind::Contact(
            if n & 1 == 0 {
                ContactSlot::First
            } else {
                ContactSlot::Second
            },
            pointer,
        ),
    };
    let sample = InputEvent {
        at: Tick(at),
        player: Player(n as u8),
        kind,
    };
    let held = data::encode(&sample);
    let mut raw = held.clone();
    match (seed >> 32) % 14 {
        0 => raw.truncate(n as usize % raw.len()),
        1 => raw.push(0),
        2 => raw[9] = (i / 8) as u8,
        3 => raw[13..17].fill(255),
        4 => {
            let j = n as usize % raw.len();
            raw[j] ^= 128
        }
        5 if raw.len() > 17 => raw[17] = 255,
        6 if raw.len() > 37 => raw[37] = 5,
        _ => (),
    }
    let decoded = data::decode::<InputEvent>(&raw);
    let reserved = matches!(decoded.as_ref().map(|e|&e.kind),Ok(InputKind::Message(m)) if m.topic.starts_with("exact.dev/"));
    let mut pending = 1u32.to_le_bytes().to_vec();
    pending.extend(&raw);
    let policy = if decoded.is_err() {
        u32::MAX
    } else if reserved {
        761
    } else {
        0
    };
    assert_eq!(
        k::gc_sim_check_capsule_inputs(&pending).unwrap(),
        policy,
        "capsule {i} {raw:02x?}"
    );
    assert_eq!(
        k::gc_sim_record_capsule_inputs(&pending, false, 9)
            .unwrap()
            .action,
        if policy == 0 { 2 } else { policy },
        "lease {i} {raw:02x?}"
    );
    let consumes = decoded.as_ref().ok().is_some_and(|e| {
        let pair = e.kind.pointer_sample().zip(sample.kind.pointer_sample());
        e.at == sample.at
            && e.player == sample.player
            && pair.is_some_and(|((a, x), (b, y))| a == b && x.view == y.view)
    });
    assert_eq!(
        k::gc_queue_consume(&raw, &held, 0).unwrap(),
        consumes,
        "held {i} {raw:02x?}"
    );
    let capsule = n & 32 != 0;
    let request = k::gc_sim_input(&raw, 0, true, capsule, false, &[0; 8], 0).unwrap();
    let mut topic = text.as_bytes().to_vec();
    if n % 17 == 0 {
        topic.push(255)
    }
    let mut dst = vec![0; topic.len() + payload.len() + 21];
    let space = k::gc_queue_frame_size(
        true,
        topic.len().try_into().unwrap(),
        payload.len().try_into().unwrap(),
    )
    .unwrap();
    assert_eq!(space, dst.len() as u64);
    let size = k::gc_sim_send(&mut dst, at, &topic, &payload).unwrap();
    if let Ok(topic) = String::from_utf8(topic) {
        let expected = InputEvent {
            at: Tick(at),
            player: Player(0),
            kind: InputKind::Message(Inbound {
                topic,
                payload: payload.clone(),
            }),
        };
        assert_eq!(size as usize, dst.len());
        assert_eq!(dst, data::encode(&expected), "send {i} {seed}");
    } else {
        assert_eq!(size, u32::MAX)
    }
    let size = k::gc_sim_set_args(&mut dst, at, true, &payload).unwrap();
    assert_eq!(
        size as u64,
        k::gc_queue_frame_size(false, 0, payload.len().try_into().unwrap()).unwrap()
    );
    let expected = InputEvent {
        at: Tick(at),
        player: Player(0),
        kind: InputKind::Arguments(payload.clone()),
    };
    assert_eq!(
        &dst[..size as usize],
        data::encode(&expected),
        "args {i} {seed}"
    );

    // Use the canonical event as one complete private log page. Exercise
    // both sides of the cursor and confirmation boundaries on every row.
    let mut page = vec![0; 20 + held.len()];
    let written = k::gc_queue_trace(&mut page, 0, true, seed >> 1, at, &held).unwrap();
    let id = (seed >> 1) + 1;
    let mut want = id.to_le_bytes().to_vec();
    want.extend(at.to_le_bytes());
    want.extend(u32::try_from(held.len()).unwrap().to_le_bytes());
    want.extend(&held);
    assert_eq!((written.status, written.serial), (0, id));
    assert_eq!(page, want, "log {i} {seed}");
    let since = match n % 3 {
        0 => 0,
        1 => id,
        _ => id + 1,
    };
    let view = k::gc_sim_inputs_queued(&page, since).unwrap();
    assert_eq!(view.status, if since > id { 7 } else { 0 });
    assert_eq!(view.count, u32::from(since == 0));
    assert_eq!(k::gc_sim_input_cursor(&page).unwrap(), id);
    assert_eq!(
        k::gc_sim_input_log_usage(&page).unwrap().bytes,
        held.len() as u64 + 8
    );
    assert_eq!(
        k::gc_queue_charge(&page, 8).unwrap(),
        held.len() as u64 + 16
    );
    let row = k::gc_queue_page(&page, since).unwrap();
    assert_eq!(row.remaining, if since > id { since } else { 0 });
    assert_eq!(row.first, if since == 0 { 20 } else { 0 });
    if since == 0 {
        assert_eq!((row.tick, row.length), (at, held.len().try_into().unwrap()))
    }
    let through = if n & 2 != 0 { at } else { at.saturating_sub(1) };
    let cut = k::gc_sim_release_inputs(&page, through, u64::MAX, false).unwrap();
    assert_eq!(cut.status, if through == u64::MAX { 8 } else { 0 });
    assert_eq!(cut.length == 0, through != u64::MAX && at <= through);
    assert_eq!(
        k::gc_queue_retain(&page, through).unwrap().length == 0,
        at < through
    );
    assert_eq!(
        k::gc_queue_trim(&page, through, true).unwrap(),
        at <= through
    );
    let short = &page[..n as usize % page.len()];
    assert_eq!(k::gc_queue_page(short, since).unwrap().status, u32::MAX);
    if !short.is_empty() {
        assert_eq!(
            k::gc_sim_inputs_queued(short, since).unwrap().status,
            u32::MAX
        );
        assert_eq!(k::gc_queue_retain(short, at).unwrap().status, u32::MAX);
    }
    let ticks = [0, seed >> 7, u64::MAX];
    let tags = [4, 5, 4];
    let mut events = [99u32; 4];
    let mut args = [88u32; 3];
    let insert_arg = i % 8 == 4;
    let plan = k::gc_queue_publish(
        0,
        at,
        &ticks,
        &tags,
        2,
        insert_arg,
        false,
        true,
        0,
        &mut events,
        &mut args,
    )
    .unwrap();
    let slot = ticks.partition_point(|&t| t <= at);
    let mut search = k::gc_queue_search(ticks.len().try_into().unwrap()).unwrap();
    while search.lo != search.hi {
        let tick = ticks[usize::try_from(search.probe).unwrap()];
        assert!(k::gc_queue_reply(&mut search, tick, at).unwrap());
    }
    assert_eq!(usize::try_from(search.lo).unwrap(), slot);
    let before = tags[..slot].iter().filter(|&&kind| kind == 4).count();
    let mut expect = vec![0, 1, 2];
    expect.insert(slot, 3);
    assert_eq!(plan.status, 0);
    assert_eq!(plan.events, 4);
    assert_eq!(events.as_slice(), expect);
    assert!(plan.refresh && plan.trace);
    if insert_arg {
        let mut expect = vec![0, 1];
        expect.insert(before, 2);
        assert_eq!(plan.arguments, 3);
        assert_eq!(args.as_slice(), expect);
    } else {
        assert_eq!(args, [88; 3]);
        assert_eq!(plan.arguments, 0)
    }
    let Ok(event) = decoded else {
        assert_eq!(request, u32::MAX, "malformed {i} {raw:02x?}");
        return false;
    };
    let mut sim = Sim::new::<Empty>(1, 0, Identity::default()).unwrap();
    let _guard = if capsule {
        sim.record_capsule_inputs().unwrap()
    } else {
        sim.record_inputs()
    };
    let arg_ok = matches!(&event.kind,InputKind::Arguments(b) if data::decode::<u32>(b).is_ok());
    let result =
        k::gc_queue_finish(request, arg_ok, false, k::gc_queue_content(false).unwrap()).unwrap();
    let expected = status(sim.input(event.clone()));
    assert_eq!(result, expected, "input {i} {raw:02x?}");
    assert_eq!(sim.input_cursor(), usize::from(expected == 0));
    if expected == 0 {
        assert_eq!(status(sim.check_capsule_inputs()), policy);
        let rows = sim.inputs_queued(0).unwrap();
        assert_eq!(data::encode(&rows[0].1), data::encode(&event));
    }
    true
}
fn main() {
    let mut seed = 0x5ea7_19c3_8264_1001u64;
    let mut valid = 0u32;
    let mut total = 0u32;
    for i in 0..1_000_000 {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let value = seed ^ (seed >> 33);
        match std::panic::catch_unwind(|| probe(i, value)) {
            Ok(accepted) => valid += u32::from(accepted),
            Err(e) => {
                eprintln!("first differing case {i}, input seed {value:#018x}");
                std::panic::resume_unwind(e)
            }
        }
        total += 1;
    }
    println!(
        "Generated {total} cases per entry, {valid} decoded, {} malformed",
        total - valid
    );
}
