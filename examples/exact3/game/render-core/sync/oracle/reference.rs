#![allow(dead_code, non_snake_case)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
fn row(name: &str, v: Vec<u32>) {
    print!("{} {}", name, 4 * (v.len() + 1));
    for n in v {
        print!(" {}", n)
    }
    println!()
}
fn main() {
    for i in 0..256u32 {
        let b = |n: u32| i & (1 << n) != 0;
        let mut v = vec![i];
        v.extend(phase(b(0), b(1), b(2), b(3), b(4), b(5), u64::from(i)));
        row("phase", v);
        let mut r = Renderer { seats: Seats(None) };
        let seat = Seat {
            presentation: None,
            known: vec![(); b(2) as usize],
            schedule: vec![(); b(3) as usize],
            serial: b(4).then_some(1),
        };
        drop(Seated {
            renderer: &mut r,
            id: 0,
            seat,
            presentation: Some(()),
            read: b(0),
            had_seat: b(1),
        });
        let action = r.seats.0.map_or(0, |s| {
            if s.presentation.is_none() {
                1
            } else {
                assert_eq!(s.serial, None);
                2
            }
        });
        row(
            "seat",
            vec![i, action, read(b(0), ((i >> 3) % 5) as u64, 2, b(1), b(2))],
        );
        let count = (i >> 4) % 3;
        let mut m = PoseMap {
            world_sub: vec![(1, 2, count)],
            extra: [vec![vec![(); b(3) as usize]], vec![]],
            sub_count: usize::from(count != 0),
        };
        let used = m.used(0);
        let active = m.update(b(0), b(1) as usize, 1 + b(2) as u32);
        let (p, k, n) = m.world_sub[0];
        row(
            "subscription",
            vec![i, used as u32, active as u32, p, k, n, m.sub_count as u32],
        );
    }
    let mut seed = 112u64;
    for i in 0..96 {
        let mut a = [0u64; 8];
        for word in &mut a {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            *word = seed;
        }
        if i < 12 {
            a.fill(0);
            match i {
                0 => (),
                1 => a.fill(u64::MAX),
                2 => a.fill(0x5555555555555555),
                3 => a[7] = 1 << 63,
                4 => {
                    a[0] = 1 << 63;
                    a[1] = 7
                }
                5 => a[0] = 0x7fff,
                6 => a[0] = 0xffff,
                7 => a[0] = 0x1ffff,
                _ => a[i - 8] = 1,
            }
        }
        let mut packed = vec![];
        runs(&a, |r| {
            packed.push((r.start as u32) | ((r.end as u32) << 16))
        });
        let mut v = vec![dense(&a, false, false) as u32, packed.len() as u32];
        for w in a {
            v.extend([w as u32, (w >> 32) as u32]);
        }
        for index in [0, 63, 64, 65, 127, 128, 575, 576] {
            v.push(settle(index, 64, 512, &a))
        }
        v.extend(packed);
        row("page", v)
    }

    for word in [0, 1, 1 << 63, 0xffaa5555, u64::MAX] {
        for presence in [0, 1, 1 << 63, 0xaaaaaaaaaaaaaaaa, u64::MAX] {
            for dense in [false, true] {
                let mut v = vec![
                    word as u32,
                    (word >> 32) as u32,
                    presence as u32,
                    (presence >> 32) as u32,
                    dense as u32,
                ];
                v.extend(marks(word, presence, dense));
                row("marks", v);
            }
        }
    }
    for breaks in [
        &[][..],
        &[0, 1, 3, 6, 7, 8, 15, 16, 17, 30, 31, 32, 100, u32::MAX][..],
    ] {
        for over in [false, true] {
            for (first, end) in [
                (0, 32),
                (2, 10),
                (5, 7),
                (8, 9),
                (15, 17),
                (101, 128),
                (u32::MAX - 1, u32::MAX),
            ] {
                let (mut cursor, mut index) = (0, first);
                while index < end {
                    let out = split(breaks, cursor, index, end, over);
                    let mut v = vec![index, end, cursor as u32, over as u32];
                    v.extend(out);
                    v.extend(breaks);
                    row("split", v);
                    cursor = out[0] as usize;
                    index = out[1];
                }
            }
        }
    }
}
