// Extra generated-binding checks for calls absent from the ordinary
// positive-test trace. These do not count as original suite witnesses.
mod k {
    include!(concat!(env!("OUT_DIR"), "/witness.rs"));
}
fn rows(src: &str, name: &str) -> Vec<Vec<u32>> {
    let data: Vec<_> = src
        .lines()
        .filter(|s| s.split_whitespace().next() == Some(name))
        .map(|s| {
            s.split_whitespace()
                .skip(if matches!(name, "names" | "formats") {
                    1
                } else {
                    2
                })
                .map(|w| w.parse().unwrap())
                .collect()
        })
        .collect();
    assert!(!data.is_empty());
    data
}
fn main() {
    for v in rows(include_str!("../../device/oracle/vectors.txt"),"cache") {
        let mut keys=[0;80];
        let mut prev=[0;2];
        let mut serial=0;
        for pair in v[1..].chunks_exact(5) {
            let mut a=[0;40];
            let mut b=[0;40];
            a[v[0] as usize]=pair[0] as u8;
            b[v[0] as usize]=pair[1] as u8;
            let plan=k::rc_view_cached(&mut keys,serial!=0,&a,&b).unwrap();
            let mut value=|n|match n {
                0=>{serial+=1;serial},
                1|2=>prev[n as usize-1],
                _=>unreachable!(),
            };
            let left=value(plan&3);
            let right=match plan>>2 {3=>left,n=>value(n)};
            assert_eq!([left,right,serial],&pair[2..]);
            prev=[left,right];
        }
    }
    let mut views=[0u64;26];
    for i in 0..2 {
        assert!(k::rc_view_commit(&mut views[13*i..13*i+13],i as u32,4+i as u64,7).unwrap());
    }
    assert_eq!(k::rc_view_forget(&mut views,0).unwrap(),1);
    let mut cursor=k::rc_view_begin(1,false).unwrap();
    assert_eq!(k::rc_view_sweep(&mut cursor,&mut views,7).unwrap(),0);
    assert_eq!(cursor.release,0);
    assert_eq!(k::rc_view_sweep(&mut cursor,&mut views,7).unwrap(),3);
    assert_eq!(k::rc_view_pick(&views[..13],1).unwrap(),5);
    let mut table = k::rc_slots_new(42).unwrap();
    let mut routes = [k::RcSlotRoute::default(); 65];
    let mut expected = std::collections::BTreeMap::new();
    for i in 0..64 {
        let header = k::rc_registration_new(42, i).unwrap();
        let key = u64::from(i * 53 % 67);
        assert_eq!(k::rc_slot_bind(&mut table, &mut routes, header, key).unwrap(), 1<<32);
        assert_eq!(k::rc_slot_bind(&mut table, &mut routes, header, key).unwrap(), u64::from(i));
        assert!(k::rc_slot_commit(&mut table, header).unwrap());
        assert!(!k::rc_slot_commit(&mut table, header).unwrap());
        expected.insert(key, u64::from(i));
        for candidate in 0..68 {
            assert_eq!(k::rc_slot_find(&table, &routes, candidate).unwrap(),
                *expected.get(&candidate).unwrap_or(&(1<<32)));
        }
        for (row, (&id, &owner)) in routes.iter().zip(&expected) {
            assert_eq!((row.look, u64::from(row.owner)), (id, owner));
        }
    }
    let header = k::rc_registration_new(42, 64).unwrap();
    assert!(k::rc_slot_bind(&mut table, &mut routes[..64], header, 100).is_err());
    assert!(k::rc_slot_find(&table, &routes[..63], 100).is_err());
    // A pair of subscribers exercises the link even on corpora with
    // only single-subscriber producers.
    let mut calls = k::RcProducerCalls::default();
    let mut list = k::RcDeadlines::default();
    assert!(k::rc_hook_install(&mut calls, 0).unwrap());
    assert_eq!(k::rc_deadline_admit(&mut list, calls, 0).unwrap(), 0);
    assert_eq!(k::rc_deadline_admit(&mut list, calls, 1).unwrap(), 1);
    assert!(k::rc_deadline_link(&mut calls, list).unwrap());
    assert_eq!(calls.next, 2);
    let values = include_str!("../../values/oracle/vectors.txt");
    for r in rows(values, "names") {
        let mut text = [0; 9];
        let n = k::rc_refusal_name(r[0] > 1, r[0] & 1, &mut text).unwrap();
        assert_eq!(n, r[1]);
        assert_eq!(
            &text[..n as usize],
            &r[2..2 + n as usize]
                .iter()
                .map(|x| *x as u8)
                .collect::<Vec<_>>()
        );
    }
    for r in rows(values, "formats") {
        let mut text = [0; 9];
        let n = k::rc_layout(r[0], &mut text).unwrap();
        assert_eq!(n, r[2]);
        assert_eq!(
            &text[..n as usize],
            &r[3..3 + n as usize]
                .iter()
                .map(|x| *x as u8)
                .collect::<Vec<_>>()
        );
    }
    for r in rows(include_str!("../../producer/oracle/vectors.txt"), "adding") {
        let lease = k::RcAdding {
            session: 2,
            epoch: 88,
        };
        assert_eq!(
            k::rc_adding_capabilities(lease, 88, r[0]).unwrap(),
            r[1] as u64
        );
    }
    for r in rows(include_str!("../../assets/oracle/vectors.txt"), "layer") {
        assert_eq!(k::rc_layer_bound(r[0], r[7], r[10]).unwrap(), r[16] != 0);
    }
    for r in rows(include_str!("../../passes/oracle/vectors.txt"), "lit") {
        let mut text = [0; 224];
        let n = k::rc_lit_message(r[4] as u64 | ((r[5] as u64) << 32), &mut text).unwrap();
        assert_eq!(
            &text[..n as usize],
            &r[6..].iter().map(|x| *x as u8).collect::<Vec<_>>()
        );
    }
    for r in rows(include_str!("../../keys/oracle/vectors.txt"), "shader") {
        let bytes: Vec<_> = r.iter().flat_map(|x| x.to_le_bytes()).collect();
        let cut = 12 + r[2] as usize;
        let n = u32::from_le_bytes(bytes[cut..cut + 4].try_into().unwrap()) as usize;
        let held = &bytes[cut + 4..cut + 4 + n];
        assert_eq!(
            k::rc_shader_origin(held, held, &bytes[12..cut]).unwrap(),
            r[1] as i64
        );
    }
    let arrived = [0u8, 1, 0, 1];
    for i in 0..6 {
        assert_eq!(
            k::rc_arrived(i, &arrived).unwrap(),
            arrived.get(i as usize) == Some(&1)
        );
    }
    let mut pass = k::rc_schedule().unwrap();
    assert_eq!((pass.name, pass.has_tile, pass.clear_depth), (1, 0, 1));
    let rect = k::RcTile {
        x: 16,
        y: 0,
        width: 16,
        height: 64,
    };
    assert!(k::rc_scheduled_pass_tile(&mut pass, rect).unwrap());
    assert_eq!(
        (
            pass.has_tile,
            pass.x,
            pass.y,
            pass.tile_width,
            pass.tile_height
        ),
        (1, 16, 0, 16, 64)
    );
    let mut declared = [0; 13];
    declared[..4].copy_from_slice(&[1, 64, 64, 1]);
    for x in [0, 16, 32, 48, 49, u32::MAX] {
        let valid = x <= 48;
        assert_eq!(
            k::rc_validate_tile_rect(64, 64, x, 0, 16, 64).unwrap(),
            valid
        );
        let mut buf = [0; 22];
        let matrix = [1f32.to_bits(); 16];
        let status = k::rc_fitted_push_tile(&declared, 0, &matrix, x, 0, 16, 64, &mut buf).unwrap();
        assert_eq!(status, if valid { 0 } else { 7 });
        if valid {
            assert_eq!(&buf[..6], &[1, 0, x, 0, 16, 64]);
            assert_eq!(&buf[6..], &matrix);
        } else {
            assert_eq!(buf, [0; 22]);
        }
    }
}
