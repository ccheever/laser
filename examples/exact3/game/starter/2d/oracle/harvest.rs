use super::*;
use exact_game_2d::ShapeKind;
use std::fmt::Write;
fn marker(sim: &Sim) -> Marker {
    *sim.world().query::<&Marker>().iter().next().unwrap().1
}
fn trace(v: &mut String, i: usize, stride: u8, sequence: &[u8]) {
    let mut sim = Sim::new::<TheGame>(
        Args {
            stride,
            paused: false,
        },
        SEED,
        IDENTITY,
    )
    .unwrap();
    let mut delivery = Delivery::new(sim.lifetime());
    let mut last = 0;
    let mut bytes = Vec::new();
    for &input in sequence {
        let before = marker(&sim);
        for (flag, key) in [(1, "left"), (2, "right")] {
            let send = |sim: &mut Sim, kind| {
                sim.input(InputEvent {
                    at: sim.tick(),
                    player: Player(0),
                    kind,
                })
                .unwrap()
            };
            if input & flag != last & flag {
                if input & flag != 0 {
                    send(&mut sim, InputKind::Pressed(key.into()))
                } else {
                    send(&mut sim, InputKind::Released(key.into()))
                }
            }
            if input & (flag << 2) != 0 {
                send(&mut sim, InputKind::Pressed(key.into()));
                send(&mut sim, InputKind::Released(key.into()));
            }
        }
        last = input;
        sim.step(1);
        let after = marker(&sim);
        let messages = sim.deliver(&mut delivery, Policy::Live).unwrap();
        let flags = u8::from(after != before)
            + 2 * u8::from(after.at != before.at)
            + 4 * u8::try_from(messages.len()).unwrap();
        bytes.extend([input, flags]);
        bytes.extend(after.at.to_le_bytes());
        bytes.extend(after.target.to_le_bytes());
        let x = sim
            .world()
            .query::<&Transform>()
            .iter()
            .next()
            .unwrap()
            .1
             .0
            .translation
            .x;
        bytes.extend(x.to_le_bytes());
    }
    let hex = bytes
        .iter()
        .map(|b| format!("\\x{b:02x}"))
        .collect::<String>();
    writeln!(v,"pub fn test_st_trace{i}() -> bool:\n\treturn st_trace(stride: {stride}, bytes: b\"{hex}\")").unwrap();
}
fn shape_row(shape: &Shape, p: Option<&Place>, side: i32, arm: i32) -> [u32; 12] {
    let (tag, a, b, c) = match shape.kind {
        ShapeKind::Box { half, corner } => (1, half.x, half.y, corner),
        ShapeKind::Ring { radius, width } => (2, radius, width, 0.),
        ShapeKind::Capsule { to, radius } => (3, to.x, to.y, radius),
        ShapeKind::Circle { radius } => (4, radius, 0., 0.),
        _ => panic!(),
    };
    let pos = p.map_or(Vec3::ZERO, |p| p.0.translation);
    [
        tag,
        u32::from_le_bytes(shape.fill),
        shape.layer as u32,
        shape.outline.map_or(0, |r| u32::from_le_bytes(r.colour)),
        shape.outline.map_or(0, |r| r.width.to_bits()),
        a.to_bits(),
        b.to_bits(),
        c.to_bits(),
        pos.x.to_bits(),
        pos.y.to_bits(),
        side as u32,
        arm as u32,
    ]
}
#[test]
fn harvest() {
    let mut v = String::from(
        r#"fn st_trace(stride: u8, bytes: Slice[u8]) -> bool:
	facets fuel
	var dst: FixedArray[u32, 3]=fixed_new()
	var at=st_setup()
	var goal=st_setup()
	let n=bytes.len/14
	for i in 0..<n:
		let off=i*14
		let b=as_u32(bytes[off])
		let mask=st_tick(at:, target: goal, stride:, lh: (b&1)!=0, lp: (b&4)!=0, rh: (b&2)!=0, rp: (b&8)!=0, edit dst: dst.as_mut_slice())
		if mask!=as_u32(bytes[off+1]): return false
		if (mask&1)!=0:
			at=as_i32(dst[0])
			goal=as_i32(dst[1])
		if as_u32(at)!=bytes.read_u32_le(off+2): return false
		if as_u32(goal)!=bytes.read_u32_le(off+6): return false
		if dst[2]!=bytes.read_u32_le(off+10): return false
	return true
"#,
    );
    let mut drive = vec![8];
    drive.extend([0; 10]);
    drive.extend([1; 6]);
    drive.extend([0; 60]);
    let mut seed = 631u32;
    let random: Vec<u8> = (0..80)
        .map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 30) as u8
        })
        .collect();
    for (i, (stride, seq)) in [
        (4, vec![8]),
        (32, vec![8]),
        (32, [vec![8], vec![0; 7]].concat()),
        (32, drive),
        (4, vec![0; 30]),
        (4, vec![1; 41]),
        (4, vec![2; 41]),
        (0, vec![4, 8]),
        (255, random.clone()),
        (7, random),
        (4, vec![4, 8, 12]),
    ]
    .into_iter()
    .enumerate()
    {
        trace(&mut v, i, stride, &seq);
    }
    for (w, h) in [(640, 360), (960, 540), (390, 844), (10, 1)] {
        let mut sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
        let mut view = View::new(
            ViewId(0),
            Size {
                width: w as f32,
                height: h as f32,
            },
            1.,
        );
        sim.advance_views(&mut [&mut view], 0, &Settings::default(), &mut |_, _| {});
        let Lens::Orthographic { height, .. } = view.camera().unwrap().0.lens else {
            panic!()
        };
        writeln!(v,"pub fn test_st_view{w}() -> bool:\n\tvar row: FixedArray[u32, 12]=fixed_new()\n\tif f32_to_bits(st_camera(w: {w}, h: {h}))!={}: return false",height.to_bits()).unwrap();
        let mut keys: Vec<_> = ["field", "circle", "centre", "shadow", "track"]
            .into_iter()
            .map(|s| (data::encode(&s.to_owned()), 0, 0))
            .collect();
        for side in [-1i32, 1] {
            keys.push((data::encode(&side), side, 0));
            for arm in [-1, 1] {
                keys.push((data::encode(&[side, arm]), side, arm));
            }
        }
        let looks = view.looks();
        let mut rows = Vec::new();
        for (k, side, arm) in keys {
            let (owner, s) = looks
                .instances::<Shape>()
                .find(|(o, _)| matches!(o,Owner::Instance{key,..} if **key==k))
                .unwrap();
            rows.push(shape_row(
                s,
                looks.row::<Place>(owner).map(|(p, _)| p),
                side,
                arm,
            ));
        }
        let e = sim.world().query::<&Marker>().iter().next().unwrap().0;
        rows.push(shape_row(looks.get::<Shape>(e).unwrap(), None, 0, 0));
        for (i, row) in rows.iter().enumerate() {
            writeln!(v,"\tif not st_view(w: {w}, h: {h}, slot: {i}, edit row: row.as_mut_slice()): return false").unwrap();
            for (j, x) in row.iter().enumerate() {
                writeln!(v, "\tif row[{j}]!={x}: return false").unwrap();
            }
        }
        writeln!(
            v,
            "\treturn not st_view(w: {w}, h: {h}, slot: 12, edit row: row.as_mut_slice())"
        )
        .unwrap();
    }
    writeln!(v,"pub fn test_st_config() -> bool:\n\tif st_default()!={} or st_paused()!={}: return false\n\tif st_identity(false)!={} or st_identity(true)!={} or st_schema()!={}: return false\n\tif st_register()!=60 or st_list(0)!=1 or st_list(1)!=2 or st_list(2)!=3 or st_list(3)!=0: return false\n\tif st_window(0)!=640 or st_window(1)!=360 or st_drive()!=1 or st_producers()!=4294967295: return false\n\treturn st_binding(0)==257 and st_binding(1)==258 and st_binding(2)==515 and st_binding(3)==516 and st_binding(4)==0",Args::default().stride,Args::default().paused,IDENTITY.logic,IDENTITY.content,SEED).unwrap();
    v.push_str(include_str!("guard.lsrk"));
    std::fs::write(std::env::var("VECTORS").unwrap(), v).unwrap();
}
