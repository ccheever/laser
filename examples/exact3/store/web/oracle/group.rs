use super::{
    codecs::{case, status},
    literal, web,
};
use crate::format::{checksum, damage, u32_at, u64_at};
use exact_store_api::Refusal;
use web::{change_header, crc32, log_first, segment_data};
use web::{Group, Ids, Segment, COPY_LIMIT, UNIT, VERSION};
include!(env!("SW_GROUP"));

fn packet(i: &mut usize, b: &[u8], start: usize) {
    case("packet", *i);
    *i += 1;
    web::take_crc32_bytes();
    let answer = original::read(b, start);
    let cost = web::take_crc32_bytes();
    let (tag, session, origin, logical, end, data) = match answer {
        None => (0, 0, 0, 0, 0, vec![]),
        Some((tag, session, origin, logical, end, data)) => {
            let t = match &tag {
                b"ExGroup2" => 1,
                b"ExEntry2" => 2,
                b"ExFloor2" => 3,
                _ => unreachable!(),
            };
            (
                t,
                session,
                origin,
                logical.map_or(u64::MAX, |v| v as u64),
                end,
                data,
            )
        }
    };
    println!("\treturn sw_test_packet(b: {}, start: {start}, tag: {tag}, session: {session}, origin: {origin}, logical: {logical}, end: {end}, expected: {}, cost: {cost})",literal(b),literal(&data));
}

fn records(i: &mut usize) {
    for (j, (before, logical, n)) in [
        (0, 4096, 8),
        (100, 4134, 32),
        (4030, 8190, 8),
        (4000, 8191, 120),
        (0, 4096, 4032),
        (0, 4096, 8200),
    ]
    .into_iter()
    .enumerate()
    {
        let mut g = Group::new(ids(9));
        if before != 0 {
            g.append(4096, &vec![0; before]);
        }
        let data = record_of(logical, n, j as u8 + 1);
        let (start, out) = g.append(logical, &data);
        case("group", j);
        println!("\treturn sw_test_append(start: {start}, logical: {logical}, covered: {}, data: {}, expected: {})",g.covered_end(),literal(&data),literal(&out));
        let at = start as usize % UNIT;
        let mut b = vec![0; at];
        b.extend(&out);
        packet(i, &b, at);
        if j == 0 {
            for p in [0, 8, 16, 24, 40, 48, 56, 60, 64, 69] {
                let mut damaged = b.clone();
                damaged[p] ^= 1;
                packet(i, &damaged, 0);
            }
            for n in [0, 7, 63, 64, b.len() - 1] {
                packet(i, &b[..n], 0);
            }
        }
        if j == 2 {
            b[UNIT] = 1;
            packet(i, &b, at);
        }
    }
    for mut data in [record(99), vec![2; 7], record(1)] {
        if data.len() > 8 {
            if data[28] == 99 {
                data.push(0)
            } else {
                data[4] ^= 1
            }
        }
        let (_, b) = Group::new(ids(9)).append(4096, &data);
        packet(i, &b, 0);
    }
}

fn hosts(i: &mut usize) {
    let mut payload = web::segment_data(7, &engine()).unwrap();
    for j in 0..5 {
        let mut g = Group::new(ids(9));
        if j == 1 {
            g.append(4096, &record(1));
        }
        let mut body = payload.clone();
        if j >= 2 {
            body[[0, 0, 1, 3, 68][j]] = 3;
        }
        let (at, b, primary) = g.host(body.clone());
        case("host", j);
        println!("\treturn sw_test_host(start: {at}, primary: {primary}, covered: {}, data: {}, expected: {})",g.covered_end(),literal(&body),literal(&b));
        let offset = (primary - at) as usize;
        packet(i, &b[offset..offset + UNIT], 0);
        packet(i, &b[offset + UNIT..], 0);
        payload[0] = 1;
    }
}

fn metadata() {
    let id = ids(9);
    let good = first();
    case("logfirst", 0);
    println!("\tvar b: FixedArray[u8, 4096]=fixed_new()\n\tif not sw_log_first(lo: {}, hi: 0, file: {}, edit dst: b.as_mut_slice()): return false\n\treturn sa_compare(a: b.as_slice(), b: {})==0",id.store,id.file,literal(&good));
    for (j, (pos, seal)) in [
        (0, false),
        (4092, false),
        (15, true),
        (16, true),
        (60, true),
        (36, true),
        (52, true),
        (9, true),
        (10, true),
        (11, true),
        (4096, false),
        (4097, false),
    ]
    .into_iter()
    .enumerate()
    {
        let mut b = good.clone();
        if pos < 4096 {
            b[pos] ^= 1;
        }
        if pos == 4096 {
            b.truncate(4095);
        }
        if seal {
            if (9..12).contains(&pos) {
                if pos == 10 {
                    b[11] = 0;
                }
                let c = checksum(&[&b[..12]]);
                b[12..16].copy_from_slice(&c.to_le_bytes());
            }
            let c = crc32(&[&b[..4092]]);
            b[4092..].copy_from_slice(&c.to_le_bytes());
        }
        let result = web::log_view(&b, id.store, id.file).err().map_or(0, status);
        case("logview", j);
        println!(
            "\treturn sw_log_view(b: {}, lo: {}, hi: 0, file: {})=={result}",
            literal(&b),
            id.store,
            id.file
        );
    }
    for (j, (epoch, num)) in [(0, 1), (u64::MAX, 0), (45, 64)].into_iter().enumerate() {
        let seg = Segment::empty(7, 4096, epoch, num).unwrap();
        case("segment", j);
        println!("\tvar b: FixedArray[u8, 4096]=fixed_new()\n\tif not sw_segment_empty(epoch: {epoch}, first: {num}, edit dst: b.as_mut_slice()): return false");
        println!("\tif sw_segment_read(b: b.as_slice(), number: true)!={} or sw_segment_read(b: b.as_slice(), number: false)!={}: return false",seg.first(),seg.epoch());
        println!(
            "\treturn sa_compare(a: b.as_slice(), b: {})==0",
            literal(&seg.logical)
        );
    }
    for (j, b) in [
        engine(),
        engine()[..35].to_vec(),
        engine()[..36].to_vec(),
        vec![1; 37],
    ]
    .into_iter()
    .enumerate()
    {
        let (code, expected) = match web::segment_data(7, &b) {
            Ok(v) => (0, v),
            Err(e) => (status(e), vec![0; 4032]),
        };
        case("engine", j);
        println!("\tvar dst: FixedArray[u8, 4032]=fixed_new()\n\tif sw_segment_data(number: 7, engine: {}, edit dst: dst.as_mut_slice())!={code}: return false\n\treturn sa_compare(a: dst.as_slice(), b: {})==0",literal(&b),literal(&expected));
    }
}

fn barrier(i: &mut usize) {
    let mut g = Group::new(ids(9));
    let (_, bytes) = g.append(4096, &vec![0; 65536]);
    assert!(g.barrier().is_none());
    assert!(!g.owes());
    g.settled();
    assert!(g.owes());
    let (at, floor) = g.floor(69632).unwrap();
    case("floor", 0);
    println!("\tvar s: FixedArray[u64, 10]=fixed_new()\n\tvar b: FixedArray[u8, 4160]=fixed_new()\n\tif not sw_test_group(edit s: s.as_mut_slice(), place: 4096, after: false): return false");
    println!("\tif sw_group_copy(s: s.as_slice(), length: 65536)!=65536 or sw_group_copy(s: s.as_slice(), length: 65537)!=0: return false");
    println!(
        "\ts[5]+={}\n\tif sw_group_due(s: s.as_slice(), mode: 2)!=0: return false",
        bytes.len()
    );
    println!("\tif sw_group_barrier(edit s: s.as_mut_slice())!=SW_LIMIT or s[5]!={at} or s[8]!=0: return false");
    println!("\tif not sw_group_settled(edit s: s.as_mut_slice()) or sw_group_view(s: s.as_slice(), field: 2)!=1: return false");
    println!("\tif not sw_group_floor(edit s: s.as_mut_slice(), mode: 0, logical: 69632, edit dst: b.as_mut_slice()): return false");
    println!("\tif sw_group_view(s: s.as_slice(), field: 0)!={} or s[8]!=0 or s[9]!=0: return false\n\treturn sa_compare(a: b.as_slice(), b: {})==0",g.place(),literal(&floor));
    packet(i, &floor, 0);
    packet(i, &floor, 4096);
    let mut g = Group::after_group(ids(9), 12288);
    let (_, b) = g.close(4101).unwrap();
    case("floor", 1);
    println!("\tvar s: FixedArray[u64, 10]=fixed_new()\n\tvar b: FixedArray[u8, 4160]=fixed_new()\n\tif not sw_test_group(edit s: s.as_mut_slice(), place: 12288, after: true): return false");
    println!("\tif sw_group_due(s: s.as_slice(), mode: 0)!=0 or not sw_group_floor(edit s: s.as_mut_slice(), mode: 1, logical: 4101, edit dst: b.as_mut_slice()): return false");
    println!(
        "\treturn sa_compare(a: b.as_slice(), b: {})==0",
        literal(&b)
    );
}

fn reserve() {
    let mut i = 0;
    for open in [true, false] {
        let mut g = Group::new(ids(9));
        if open {
            g.append(4096, &record(1));
        }
        for (end, extent, prefix, count) in [
            (4096, 0, 0, 32),
            (4097, 4096, 8192, 4024),
            (8190, 5000, 0, 4087),
            (8191, 0, 4096, 65536),
            (10, 100000, 1000, 7),
            (4096, 30000, 0, 65000),
            (4120, 0, 0, 3970),
        ] {
            case("reservation", i);
            i += 1;
            let n = g.reservation(end, extent, prefix, count);
            println!("\tvar s: FixedArray[u64, 10]=fixed_new()\n\tif not sw_test_group(edit s: s.as_mut_slice(), place: 4096, after: false): return false");
            println!("\ts[5]={}\n\ts[6]={}\n\treturn sw_group_reservation(s: s.as_slice(), end: {end}, extent: {extent}, prefix: {prefix}, record: {count})=={n}",g.place(),g.place()-4096);
        }
    }
}
pub fn tests() {
    meter();
    metadata();
    let mut i = 0;
    records(&mut i);
    hosts(&mut i);
    barrier(&mut i);
    reserve();
}

fn meter() {
    let mut group = Group::new(ids(9));
    let payload = web::segment_data(7, &engine()).unwrap();
    let data = record(33);
    web::take_crc32_bytes();
    first();
    let unit = web::take_crc32_bytes();
    group.host(payload);
    let hosts = web::take_crc32_bytes();
    group.append(4096, &data);
    let written = web::take_crc32_bytes();
    group.barrier();
    group.settled();
    group.close(4136).unwrap();
    let floor = web::take_crc32_bytes();
    case("groupwork", 0);
    println!("\tvar m: FixedArray[u64, 1]=fixed_new()");
    for (event, n, expected) in [
        (4, 4096, unit),
        (1, 0, hosts),
        (0, data.len(), written),
        (2, 0, floor),
        (3, hosts as usize, hosts),
        (4, 4095, 0),
    ] {
        println!("\tif not sw_group_work(edit meter: m.as_mut_slice(), event: {event}, n: {n}): return false");
        println!(
            "\tif sw_take_crc32_bytes(edit meter: m.as_mut_slice())!={expected}: return false"
        );
    }
    println!("\treturn true");
}

fn chain_case(i: &mut usize, b: &[u8], from: usize, until: Option<usize>, chain: web::Chain) {
    case(
        match *i {
            0..=2 => "sessions",
            3..=10 => "frozen",
            11..=15 => "mirror",
            16..=19 => "witness",
            _ => "chainerror",
        },
        *i,
    );
    *i += 1;
    web::take_crc32_bytes();
    let result = web::replay_by(b, &ids(0), from, until, chain);
    let cost = web::take_crc32_bytes();
    let mut summary = vec![];
    let mut rows = vec![];
    let code = match result {
        Ok(r) => {
            summary.extend((r.end as u64).to_le_bytes());
            summary.extend([r.zero as u8, r.fresh as u8]);
            summary.extend((r.floor.unwrap_or_default() as u64).to_le_bytes());
            summary.push(r.copied_end.is_some() as u8);
            if let Some((session, end)) = r.copied_end {
                summary.extend(session.to_le_bytes());
                summary.extend(end.to_le_bytes());
            }
            for s in r.segments {
                rows.push(0);
                rows.extend(s.number.to_le_bytes());
                rows.extend((s.frame as u64).to_le_bytes());
                rows.extend(&s.logical[..UNIT]);
                for (offset, n) in s.records {
                    rows.push(1 + s.group_starts.contains(&offset) as u8);
                    rows.extend((offset as u64).to_le_bytes());
                    rows.extend((n as u32).to_le_bytes());
                    rows.extend(&s.logical[offset..offset + n]);
                }
            }
            0
        }
        Err(e) => status(e),
    };
    assert!(b.len() <= 65536);
    println!("\treturn sw_test_chain(b: {}, from_pos: {from}, until: {}, mode: {}, status: {code}, cost: {cost}, summary: {}, expected: {})",literal(b),until.map_or(u64::MAX,|n|n as u64),chain as u32,literal(&summary),literal(&rows));
}

pub fn walk() {
    use web::Chain::*;
    let mut i = 0;
    let mut check =
        |bytes: &[u8], from, until, chain| chain_case(&mut i, bytes, from, until, chain);
    let stale = original::history();
    for mode in [Sound, SessionAnywhere, CopyTwice] {
        check(&stale, UNIT, None, mode);
    }
    let (b, frame) = frozen_inside_a_group(100);
    let end = web::replay(&b, &ids(0), frame, None).unwrap().end;
    let all = web::replay(&b, &ids(0), UNIT, None).unwrap();
    let mut segments = all.segments.clone();
    segments.insert(1, Segment::empty(88, 0, 9, 10).unwrap());
    let mut replay = all;
    replay.segments = segments;
    case("flatten", 0);
    println!("\tvar cursor: FixedArray[u32, 3]=fixed_new()");
    let mut j = 0;
    for (index, segment) in replay.segments.iter().enumerate() {
        let n = segment.records.len();
        for pos in 0..n {
            assert_eq!(replay.records()[j], segment.records[pos]);
            println!("\tif sw_chain_cursor(edit cursor: cursor.as_mut_slice(), count: 3, length: {n})!=2 or cursor[0]!={index} or cursor[2]!={pos}: return false");
            j += 1;
        }
        let step = u32::from(index < 2);
        println!("\tif sw_chain_cursor(edit cursor: cursor.as_mut_slice(), count: 3, length: {n})!={step}: return false");
    }
    println!("\treturn cursor[0]==3");
    for (from, until) in [
        (UNIT, None),
        (frame, None),
        (frame, Some(end)),
        (frame, Some(end + UNIT)),
    ] {
        check(&b, from, until, Sound);
    }
    let mut dead = b.clone();
    dead[5 * UNIT + 100] ^= 1;
    dead[9 * UNIT + 100] ^= 1;
    assert!(web::replay_by(&dead, &ids(0), frame, None, FromOrigin).is_err());
    check(&dead, frame, None, Sound);
    check(&dead, frame, None, FromOrigin);
    let mut broken = b.clone();
    broken[frame] ^= 1;
    check(&broken, frame, None, Sound);
    check(&broken, UNIT, None, Sound);
    check(&b[..UNIT], UNIT, None, Sound);
    let mut b = first();
    let mut g = opened(&mut b, ids(9));
    let (at, bytes) = g.append(4096, &record(1));
    put(&mut b, at, &bytes);
    let (copy, bytes) = g.barrier().unwrap();
    put(&mut b, copy, &bytes);
    g.settled();
    check(&b, UNIT, None, Sound);
    let mut conflict = b.clone();
    let (_, other) = Group::at(ids(9), at).append(4096, &record(2));
    put(&mut conflict, copy, &other);
    check(&conflict, UNIT, None, Sound);
    let mut damaged = b.clone();
    damaged[at as usize + 60] ^= 1;
    check(&damaged, UNIT, None, Sound);
    check(&b[..copy as usize], UNIT, None, Sound);
    let (floor, bytes) = g.close(4136).unwrap();
    put(&mut b, floor, &bytes);
    check(&b, UNIT, None, Sound);
    b[floor as usize] ^= 1;
    check(&b, UNIT, None, Sound);
    b[at as usize] ^= 1;
    b[copy as usize] ^= 1;
    check(&b, UNIT, None, Sound);
    check(&b, UNIT, None, NoWitness);
    for logical in [4096, 4097] {
        let mut b = first();
        let mut g = opened(&mut b, ids(9));
        let (at, bytes) = g.append(logical, &record(4));
        put(&mut b, at, &bytes);
        check(&b, UNIT, None, Sound);
    }
    let mut b = first();
    let mut g = Group::new(ids(9));
    let (at, bytes) = g.append(4096, &record(5));
    put(&mut b, at, &bytes);
    check(&b, UNIT, None, Sound);
}
