// This driver links the unmodified sources crate and the generated K ABI.
use super::{bridge as k, Vec3, Window};
use exact_game_physics_sources::union;
fn bounds(a: [u32; 6]) -> Window {
    let [x, y, z, u, v, w] = a.map(f32::from_bits);
    Window {
        min: Vec3::new(x, y, z),
        max: Vec3::new(u, v, w),
    }
}
fn bits(a: Window) -> [u32; 6] {
    [a.min.x, a.min.y, a.min.z, a.max.x, a.max.y, a.max.z].map(f32::to_bits)
}
fn travel() -> usize {
    let mut count = 0;
    let mut seed = 0x83bed175u32;
    for i in 0..6 {
        for j in 0..512 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let x = [
                0u32, 0x80000000, 0xff800000, 0x7f800000, 0x7fc00001, 1, 0x80000001,
            ]
            .get(j)
            .copied()
            .unwrap_or(seed);
            for flip in [false, true] {
                let mut base = [
                    0xbf800000, 0xbf800000, 0xbf800000, 0x3f800000, 0x3f800000, 0x3f800000,
                ];
                let mut path = [
                    0xc0000000, 0xc0000000, 0xc0000000, 0x40000000, 0x40000000, 0x40000000,
                ];
                if flip {
                    base[i] = x;
                } else {
                    path[i] = x;
                }
                let mut rows = [k::PsTravel::default()];
                let mut grew = [0];
                let n = k::ps_travel(13, &base, &path, true, &mut rows, &mut grew).unwrap();
                let accept = !bounds(base).contains(&bounds(path));
                assert_eq!(
                    (n, grew[0]),
                    (accept as u32, accept as u32),
                    "{i} {j} {flip}"
                );
                let mut out = [0; 6];
                assert_eq!(
                    k::ps_travel_bound(&rows[..n as usize], 13, &base, &mut out).unwrap(),
                    6
                );
                let expected = if accept {
                    bits(union(bounds(base), bounds(path)))
                } else {
                    base
                };
                for (a, b) in out.into_iter().zip(expected) {
                    assert!(
                        a == b || f32::from_bits(a).is_nan() && f32::from_bits(b).is_nan(),
                        "{i} {j} {flip} {a:08x} {b:08x}"
                    );
                }
                count += 1;
            }
        }
    }
    let keys = [1u64, 7, 1, 8, 3, 4, 4, 5, 4, 6];
    for id in 0..6 {
        let rows = keys.as_chunks::<2>().0;
        let lo = rows.partition_point(|r| r[0] < id);
        let hi = rows.partition_point(|r| r[0] <= id);
        assert_eq!(
            k::ps_sweep_span(&keys, id).unwrap(),
            ((lo as u64) << 32) | hi as u64
        );
    }
    count
}
pub fn run() {
    frontier();
    assert_eq!(k::ps_saved_step(1,7,7,true,&mut [0;3]).unwrap(),1);
    assert_eq!(k::ps_validate(0,false,0,7,7,true).unwrap(),1);
    polygons();
    reverse();
    changes();
    fans();
    invalidations();
    println!("travel comparisons {}", travel());
}

fn invalidations() {
    let mut data = Vec::new();
    let mut expected = std::collections::BTreeSet::new();
    for i in (0..140u64).rev() {
        let a = i % 11;
        let b = 32 + (i % 7);
        let (owner, other) = if i % 2 == 0 { (a, b) } else { (b, a) };
        let mode = (i % 3) as u32;
        let s = [0, i, i, 1 << 32, 0xffffffff, 1 << 32];
        let mut dst = [k::PsInvalid::default(); 6];
        let n = k::ps_invalidate(owner, other, mode, &s, &mut dst).unwrap() as usize;
        data.extend_from_slice(&dst[..n]);
        match mode {
            1 => {
                expected.insert((a, b, owner, None));
            }
            2 => {
                for id in s {
                    if let Ok(id) = u32::try_from(id) {
                        expected.insert((a, b, owner, Some(id)));
                    }
                }
            }
            _ => {}
        }
    }
    let n = k::ps_invalid_order(&mut data).unwrap() as usize;
    assert_eq!(n, expected.len());
    for (row, &(a, b, owner, slot)) in data[..n].iter().zip(&expected) {
        assert_eq!(
            (row.low, row.high, row.owner, row.code),
            (a, b, owner, slot.map_or(0, |x| u64::from(x) + 1))
        );
        let target = slot.unwrap_or(123);
        assert!(k::ps_invalid_hit(&data[..n], a, b, target, target).unwrap());
    }
}

fn fans() {
    for word in [0u32,0x80000000,0xff800000,0x7f800000,0x7fc00001,1,0x80000001] {
        let mut s=[0;5];
        let mut p=[k::PsCoords::default();12];
        assert_eq!(k::ps_walk_fan(1,1,false,false,0,0,&[0;3],&mut s,&mut p).unwrap(),1);
        assert_eq!(k::ps_walk_fan(1,1,true,true,1,2,&[word;3],&mut s,&mut p).unwrap(),0);
        assert_eq!(s[2],1);
        assert_eq!([p[0].x,p[0].y,p[0].z].map(f32::to_bits),[word;3]);
    }
}

fn changes() {
    for i in 0..144u64 {
        let rows:[_;12]=std::array::from_fn(|j|{
            let n=i+j as u64;
            k::PsPatchObservation{x:n%3,y:n%5%2,slot:if n%7==0{1<<32}else{n},present:(n%4!=1) as u32}
        });
        for wake in [false,true]{
            let mut dst=[0;12];
            let expected:[_;12]=std::array::from_fn(|j|{
                let r=rows[j];
                let start=(1-j/6)*6;
                if r.present==1 && (wake || !rows[start..start+6].iter().any(|q|q.present==1 && (q.x,q.y)==(r.x,r.y))){r.slot}else{1<<32}
            });
            let n=k::ps_change_slots(wake,&rows,&mut dst).unwrap();
            assert_eq!(dst,expected);
            assert_eq!(n as usize,dst.iter().filter(|&&x|x<1<<32).count());
        }
    }
}

fn reverse() {
    let mut rows=Vec::new();
    let mut expected=std::collections::BTreeMap::new();
    for j in 0..511u32 {
        let id=0x80000001+((37*j)%131);
        let key=[u64::from(j),!u64::from(j)];
        expected.entry(id).or_insert((key,j));
        rows.push(k::PsReverse::default());
        let n=k::ps_reverse(id,&key,j,&mut rows).unwrap() as usize;
        assert_eq!(n,expected.len());
        rows.truncate(n);
        for (r,(&num,&(b,ord))) in rows.iter().zip(&expected){
            assert_eq!((r.id,[r.x,r.y],r.ordinal),(num,b,ord));
        }
        let mut picks=[0;4];
        assert_eq!(k::ps_reverse_picks(&[0,id,0,id],&rows,1,&mut picks).unwrap(),1);
        assert_eq!(rows[picks[0] as usize].id,id);
    }
}

fn polygons() {
    let mut dst=[k::PsPolygon::default()];
    for count in [0,1,u32::MAX as u64,1<<32,u64::MAX] {
        for low in [false,true] {
            for source in [false,true] {
                let ok=k::ps_add_polygon(count,low,source,9,7,&mut dst).unwrap();
                assert_eq!(ok,u32::try_from(count).is_ok());
                if ok {
                    let p=dst[0];
                    assert_eq!((p.key,p.second),(count as u32,0));
                    assert_eq!((p.left,p.right,p.low,p.high),if low{(0,1,9,7)}else{(1,0,7,9)});
                    assert_eq!(p.surface,if source{(!low) as u32}else{2});
                }
            }
        }
    }
    for flags in 0..16 {
        let mut d=[k::PsDirection::default();2];
        for i in 0..4 {
            for j in 0..4 {
                let n=k::ps_directions(i,j,flags&1!=0,flags&2!=0,flags&4!=0,flags&8!=0,&mut d).unwrap();
                let yes=i!=j && flags&7==6 && (i<j || flags&8==0);
                assert_eq!(n,if yes{2}else{0});
                if yes {assert_eq!(d.map(|r|(r.primary,r.second)),[(i,j),(j,i)]);}
            }
        }
    }
}

fn frontier() {
    let movers = [1u32, 3, 17, u32::MAX];
    let swept: Vec<_> = (0..127u64).map(|i| (i / 5 * 2, i * 3)).collect();
    let packed: Vec<_> = swept.iter().flat_map(|&(a,b)| [a,b]).collect();
    for owner in 0..55 {
        for (tag, changed) in [(0,false),(1,false),(1,true),(2,false),(3,true)] {
            let advance = tag == 1 && changed;
            let expected: Vec<_> = if advance {
                swept.iter().filter(|p| p.0 == owner).map(|p| p.1 as u32).collect()
            } else {
                movers.to_vec()
            };
            let control = expected.len() as u64 | (((advance || tag >= 2) as u64) << 32);
            for size in [0, expected.len().saturating_sub(1), expected.len(), expected.len()+1] {
                let mut ids = vec![123;size];
                let plan = k::ps_frontier(owner,tag,changed,&movers,&packed,&mut ids).unwrap();
                assert_eq!(plan,control);
                if size >= expected.len() {
                    assert_eq!(&ids[..expected.len()],expected.as_slice());
                    assert!(ids[expected.len()..].iter().all(|&v|v==123));
                } else {
                    assert_eq!(ids,vec![123;size]);
                }
            }
        }
    }
}
