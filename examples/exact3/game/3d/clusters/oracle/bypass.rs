fn check_lights() {
    let l = Lamp::new([1., 0.5, 0.25], 16., 4.);
    let value = k::G3Lamp {
        red: l.colour[0].to_bits(),
        green: l.colour[1].to_bits(),
        blue: l.colour[2].to_bits(),
        intensity: l.intensity.to_bits(),
        range: l.range.to_bits(),
    };
    let offset = -Vec3::Y * 2.;
    let axis = -Vec3::Y;
    let normal = Vec3::Y;
    let v = [
        offset.x, offset.y, offset.z, axis.x, axis.y, axis.z, normal.x, normal.y, normal.z,
    ]
    .map(f32::to_bits);
    let mut out = [0; 3];
    assert!(k::g3_lamp_illuminance(&value, &v, &mut out).unwrap());
    assert_eq!(out, l.illuminance(offset, normal).map(f32::to_bits));
    let s = Spot::new(l.colour, l.intensity, l.range, 0.3, 0.7);
    let a = k::G3Spot {
        lamp: 0,
        inner: s.inner.to_bits(),
        outer: s.outer.to_bits(),
    };
    assert!(k::g3_spot_illuminance(&value, a, &v, &mut out).unwrap());
    assert_eq!(out, s.illuminance(offset, axis, normal).map(f32::to_bits));
}

fn check_grid() {
    assert_eq!(k::g3_cluster_loss(&[],false,&mut []).unwrap(),u32::MAX);
    let read = |bytes: &[u8]| {
        bytes
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
            .collect::<Vec<_>>()
    };
    let rows = read(include_bytes!("projection.bin"));
    for r in rows.chunks_exact(102) {
        let lamp = k::G3Lamp {
            red: r[17],
            green: r[18],
            blue: r[19],
            intensity: r[20],
            range: r[21],
        };
        let mut light = [0; 16];
        let mut p = [0; 44];
        let mut h = [0; 16];
        assert!(k::g3_cluster_light(&lamp, r[22], r[23], &r[24..31], &mut light).unwrap());
        assert_eq!(&light, &r[36..52]);
        assert!(k::g3_cluster_project(&r[..17], &mut p).unwrap());
        assert_eq!(&p[17..], &r[52..79]);
        assert!(k::g3_cluster_header(&p, &r[31..35], &mut h).unwrap());
        assert_eq!(&h, &r[79..95]);
        let b = k::g3_cluster_bounds(&p, &light).unwrap();
        assert_eq!(&[b.x0, b.x1, b.y0, b.y1, b.z0, b.z1], &r[95..101]);
        assert_eq!(k::g3_cluster_score(&p, &light, r[35]).unwrap(), r[101]);
    }
    let nearest = read(include_bytes!("nearest.bin"));
    let mut order = [0; 99];
    let n = k::g3_cluster_nearest(&nearest[..17], &nearest[17..545], &mut order).unwrap();
    assert_eq!(n, nearest[545]);
    assert_eq!(&order[..n as usize], &nearest[546..]);

    let mut state = vec![0; k::g3_grid_words(0).unwrap() as usize];
    let mut runs = vec![0; k::g3_grid_words(1).unwrap() as usize];
    let mut data = vec![0; k::g3_grid_words(2).unwrap() as usize];
    assert_eq!(state.len(), 33314);
    let trace = read(include_bytes!("grid.bin"));
    let mut p = 1;
    for _ in 0..trace[0] {
        let end = p + 23 + trace[p + 22] as usize * 16;
        let w = k::g3_grid_update(
            &trace[p..p + 17],
            &trace[p + 23..end],
            &trace[p + 17..p + 21],
            trace[p + 21] != 0,
            &mut state,
            &mut runs,
            &mut data,
        )
        .unwrap();
        p = end;
        let counts = [
            w.visited,
            w.reached,
            w.written,
            w.bytes,
            w.candidates,
            w.allocations,
            w.writes,
        ];
        assert_eq!(&counts.map(|v| u32::try_from(v).unwrap()), &trace[p..p + 7]);
        p += 7;
        let n = 2 + trace[p] as usize * 3;
        assert_eq!(&runs[..n], &trace[p..p + n]);
        p += n;
        let mut k = 0;
        while k < w.bytes as usize / 4 {
            let v = trace[p];
            p += 1;
            let count = if v == 0 {
                p += 1;
                trace[p - 1] as usize
            } else {
                1
            };
            assert!(data[k..k + count].iter().all(|&x| x == v));
            k += count;
        }
        assert_eq!(k, w.bytes as usize / 4);
    }
    assert_eq!(p, trace.len());
}

fn check_admission() {
    let mut state = [0; 7];
    assert_eq!(k::g3_room_begin(3, 2, 1, &mut state).unwrap(), 1);
    assert_eq!(k::g3_room_complete(1, 0, &mut state).unwrap(), 2);
    assert_eq!(k::g3_room_capacity(0, 132).unwrap(), 1096);
    let mut frame = [0; 132];
    frame[0] = 132;
    frame[1] = 128;
    frame[128] = 130;
    frame[129] = 131;
    let mut wire = [0; 1096];
    assert_eq!(k::g3_room_frame(0, &mut frame, &mut wire).unwrap(), 40);
    assert_eq!(&wire[..4], &36u32.to_le_bytes());
    assert_eq!(
        k::g3_room_stream(0, 1, &mut state, &mut frame, &mut wire).unwrap(),
        1
    );
    assert_eq!(k::g3_lamp_registration(0).unwrap(), 127);
    let mut buf = [0; 9];
    assert_eq!(k::g3_lamp_name(1, &mut buf).unwrap(), 4);
    assert_eq!(&buf[..4], b"Lamp");
    assert_eq!(k::g3_lamp_report(0, &[], &[], 0, &mut []).unwrap(), 1);
    let mut ids = [0; 3];
    assert_eq!(k::g3_lamp_view(8, false, &mut ids).unwrap(), 0);
    assert_eq!(ids, [1, 8, 0]);
    let fault = k::g3_lamp_seed(true, 2).unwrap();
    assert_eq!(fault.tag, 2);
    assert_eq!(k::g3_lamp_plan(fault, false).unwrap(), 1);
    assert_eq!(k::g3_lamp_limit(301).unwrap(), 256);
    assert_eq!(
        k::g3_lamp_work(&Default::default(), &Default::default(), 7, false)
            .unwrap()
            .visited,
        7
    );
    assert_eq!(k::g3_lamp_capacity(0, 3, 1).unwrap(), 4);
    assert_eq!(
        k::g3_lamp_text(0, fault, b"abc", b"d", &mut buf).unwrap(),
        4
    );
    assert_eq!(&buf[..4], b"abcd");
    let len = k::g3_lamp_words(0, 1).unwrap();
    assert_eq!(len, 21);
    let mut bank = vec![0; len as usize];
    let mut actions = [0];
    assert!(k::g3_lamp_sync(
        &[0; 8],
        &[],
        &[0, 0, 0, 0, 0, 0, 0, 0xff000000],
        &mut bank,
        &mut [],
        &mut actions
    )
    .unwrap());
    assert_eq!(&bank[..4], &[1, 1, 0, 1]);
    assert_eq!(actions, [2]);
    bank[16] = 1;
    assert_eq!(k::g3_lamp_visit(&bank, 0, 5).unwrap().key, 1);
    let mut pair = [0; 20];
    pair[6] = 1f32.to_bits();
    pair[16] = 1f32.to_bits();
    pair[10] = 2f32.to_bits();
    let mut pose = [0; 10];
    assert_eq!(
        k::g3_lamp_pose(&pair, 0.5f32.to_bits(), false, &mut pose).unwrap(),
        2
    );
    assert_eq!(pose[0], 1f32.to_bits());
    let mut light = [0; 16];
    let matrix = [1., 0., 0., 3., 0., 1., 0., 1., 0., 0., 1., 9f32].map(f32::to_bits);
    assert_eq!(k::g3_lamp_socket(2, &matrix, &mut light).unwrap(), 1);
    assert_eq!(light[0], 3f32.to_bits());
    let mut tile = [0; 10];
    tile[8] = 4f32.to_bits();
    tile[9] = 6f32.to_bits();
    assert!(k::g3_lamp_tile(&mut bank, &mut [], 0, &tile, &[], &mut light).unwrap());
    assert_eq!(light[13..15], tile[8..10]);
    let record = k::g3_lamp_new(1, 2, 3, 4, 5).unwrap();
    assert_eq!(
        [
            record.red,
            record.green,
            record.blue,
            record.intensity,
            record.range
        ],
        [1, 2, 3, 4, 5]
    );
    let angle = k::g3_spot_new(7, 8, 9).unwrap();
    assert_eq!([angle.lamp, angle.inner, angle.outer], [7, 8, 9]);
    assert_eq!(k::g3_lamp_list(0).unwrap(), lamp_list().id.0);
    for (i, row) in lamp_list().looks.iter().enumerate() {
        assert_eq!(k::g3_lamp_list(i as u32 + 1).unwrap(), row.id);
    }
    assert_eq!(k::g3_lamp_hooks(false, true).unwrap(), 4);
    assert_eq!(k::g3_lamp_hooks(true, false).unwrap(), 3);
    let mut dst = [0; 8];
    let mut row = [1, 0x3f800000, 0x3f000000, 0, 0, 0, 0, 0];
    assert_eq!(k::g3_lamp_batch(&row, &mut dst).unwrap(), 0);
    assert_eq!(dst[7], 0xff007fff);
    row[5] = 0xbf800000;
    assert_eq!(k::g3_lamp_batch(&row, &mut dst).unwrap(), 3);
}
