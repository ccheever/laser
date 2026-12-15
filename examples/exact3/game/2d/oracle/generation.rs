fn generations() {
    use exact_game_fx::{Effect, Emit, Id, Named, Table, Tick};
    let owner = Owner::Instance {
        scope: (7, 3),
        key: vec![0, 255, 1].into(),
    };
    let table = Table::build(&[Named::new("row", Effect::burst(7).definition())], 60, 8).unwrap();
    let longest = table.effect(Id(0)).unwrap().longest;
    for i in 0..18 {
        let mut g = Emit::burst(Id(0)).now;
        g.since = Tick(0x100000003);
        g.phase = 128;
        g.order_y = i % 2 != 0;
        g.key = -1;
        g.layer = -2;
        g.tint = [123, 45, 6, 255];
        g.density = 0.5;
        match i {
            0 => g.since = Tick(u64::MAX),
            1 => g.phase = 0,
            2 => g.burst = false,
            3 => {
                g.burst = false;
                g.until = Some(Tick(23))
            }
            4 => g.extent = -1.,
            5 => g.scale = f32::INFINITY,
            6 => g.density = f32::NAN,
            7 => g.density = -0.1,
            8 => g.density = 1.01,
            9 => g.seed = Some(0),
            10 => g.seed = Some(u32::MAX),
            11 => g.density = 0.,
            12 => g.density = 1.,
            13 => g.density = 1. / 131072.,
            _ => (),
        }
        let ring = (i % 2 == 1).then_some((100, 12));
        let previous = if i == 14 { u64::MAX } else { 0 };
        let end = g.deadline(&table).unwrap().0.max(previous);
        let mut w = generation_words(&g, ring).to_vec();
        w.push(longest);
        w.extend(halves(previous));
        w.extend(halves(end));
        match g.payload(&owner, ring) {
            Ok(bytes) => {
                w.push(0);
                w.extend(
                    bytes
                        .chunks_exact(4)
                        .map(|b| u32::from_le_bytes(b.try_into().unwrap())),
                );
            }
            Err(e) => w.push(match e.field {
                "density" => 17,
                "extent/scale" => 18,
                _ => panic!(),
            }),
        }
        row("fx", &w);
    }
    for i in 0..8 {
        let mut before = [5u8; 48];
        let bytes = [5; 48];
        if i == 1 {
            before[47] ^= 1
        }
        if i == 2 {
            before[0] ^= 1
        }
        let words = [7, 8];
        let sort = 3;
        let fresh = i == 0;
        let mut r = Old {
            sort,
            words,
            payload: None,
        };
        if i == 3 {
            r.words[0] ^= 1
        }
        if i == 4 {
            r.words[1] ^= 1
        }
        if i == 5 || i == 6 {
            r.sort = 0
        }
        let mut w = vec![
            i,
            before[0] as u32,
            before[47] as u32,
            r.sort as u32,
            r.words[0],
            r.words[1],
        ];
        w.push(stock_update(fresh, (i != 7).then_some(r), words, sort, i == 6) as u32);
        w.push(stock_write(fresh, [before], 0, bytes) as u32);
        row("fxwrite", &w);
    }
}
