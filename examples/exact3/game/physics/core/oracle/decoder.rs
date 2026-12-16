// Run against the stock crate, never against the overlay.
use exact_game_data::{encode, Data, DecodeError, Reader};
use exact_game_physics_core::*;
include!(concat!(env!("S"), "/abi/pc.rs"));

const SAMPLES: usize = 1_000_000;
const SEED: u64 = 0xd1b54a32d192ed03;

fn next(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

fn failure(e: DecodeError, row: bool) -> (u32, usize) {
    match e {
        DecodeError::End { at } => (1, at),
        DecodeError::Invalid { at, what } => (match what {
            "a bool" => 2,
            "expected canonical impact impulse" if row => 3,
            "a count within the bytes" if !row => 3,
            "a physics layout version this reader knows" if !row => 4,
            _ => panic!("unknown error {what}"),
        }, at),
        _ => panic!("unexpected error {e:?}"),
    }
}

fn rows<T: Data + Default>(id: u32) {
    let mut seed = SEED ^ u64::from(id);
    let width = encode(&T::default()).len();
    let mut totals = [0u32; 4];
    let mut bytes = [0u8; 104];
    let mut dst = [0u8; 104];
    let mut fields = [0u64; 20];
    for i in 0..SAMPLES {
        let mut n = width;
        if id == 31 {
            // Two optional payloads. A false tag omits that payload.
            let a = (i >> 8) & 1;
            let b = (i >> 9) & 1;
            n = 18 + 60 * a + 8 * b;
        }
        for chunk in bytes[..(n + 8) & !7].chunks_exact_mut(8) {
            chunk.copy_from_slice(&next(&mut seed).to_le_bytes());
        }
        if id == 31 {
            let a = (i >> 8) & 1;
            bytes[16] = a as u8;
            bytes[17 + 60 * a] = ((i >> 9) & 1) as u8;
            match (i >> 10) & 3 {
                0 => bytes[16] = i as u8,
                1 => bytes[17 + 60 * a] = i as u8,
                _ => {}
            }
        }
        if id == 28 && i % 8 == 0 {
            bytes[44..48].copy_from_slice(&(-0.0f32).to_le_bytes());
        }
        if i % 13 == 1 {
            let k = (i / 13) % (n / 4).max(1);
            let bits = [0u32, u32::MAX, 0x80000000, 0x7f800000, 0x7f800001, 1][i % 6];
            if n >= 4 { bytes[4*k..4*k+4].copy_from_slice(&bits.to_le_bytes()); }
        }
        let end = match i % 5 {
            1 => (i / 5) % n, 2 => n - 1, 3 => n + 1, _ => n,
        };
        let src = &bytes[..end];
        let mut r = Reader::new(src);
        let answer = T::decode(&mut r);
        let k = ffi::pc_row_decode(id, src, &mut fields)
            .unwrap_or_else(|e| panic!("row={id} i={i} {src:02x?} {e:?}"));
        let (code, at) = match answer {
            Ok(v) => {
                let want = encode(&v);
                let len = ffi::pc_row_encode(id, &fields, &mut dst).unwrap() as usize;
                assert_eq!(dst.get(..len), Some(want.as_slice()), "row={id} i={i} {src:02x?}");
                (0, 0)
            }
            Err(e) => failure(e, true),
        };
        assert_eq!((k.code, k.at as usize, k.pos as usize), (code, at, r.position()),
                   "row={id} i={i} {src:02x?}");
        totals[code as usize] += 1;
    }
    assert!(totals[0] != 0 && totals[1] != 0);
    if id == 31 { assert!(totals[2] != 0); }
    if id == 28 { assert!(totals[3] != 0); }
    println!("row-{id} {totals:?}");
}

fn saved(blob: bool) {
    let mut seed = SEED;
    let mut totals = [0u32; 5];
    let mut bytes = [0u8; 96];
    let mut ids = [0u32; 22];
    for i in 0..SAMPLES {
        for chunk in bytes.chunks_exact_mut(8) {
            chunk.copy_from_slice(&next(&mut seed).to_le_bytes());
        }
        let a = i / 16 % 11;
        let b = i / 176 % 11;
        let n = 9 + 4 * (a + b);
        bytes[0] = (i & 1) as u8;
        bytes[1..5].copy_from_slice(&u32::try_from(a).unwrap().to_le_bytes());
        bytes[5+4*a..9+4*a].copy_from_slice(&u32::try_from(b).unwrap().to_le_bytes());
        let end = match i % 16 {
            0 => { bytes[0] = (i / 16) as u8; n }
            1 => { bytes[0] = 255; (i / 16) % 7 }
            2 | 3 => {
                let offset = if i % 16 == 2 { 1 } else { 5 + 4*a };
                let space = u32::try_from(n-offset-4).unwrap();
                let v = [u32::MAX, space, space+1, space/4+1, 0][i/16%5];
                bytes[offset..offset+4].copy_from_slice(&v.to_le_bytes());
                n
            }
            4..=8 => next(&mut seed) as usize % n,
            9 => n+1,
            _ => n,
        };
        let src = &bytes[..end];
        let mut r = Reader::new(src);
        let answer = if blob { read_saved(&mut r) } else { Owed::decode(&mut r) };
        let k = if blob { ffi::pc_read_saved(src, &mut ids) } else { ffi::pc_owed_decode(src, &mut ids) }
            .unwrap_or_else(|e| panic!("saved i={i} {src:02x?} {e:?}"));
        let (code, at) = match answer {
            Ok(o) => {
                if !blob {
                    let mut output = [0xa5; 96];
                    let len = ffi::pc_owed_encode(o.fresh,&o.edited,&o.targeted,&mut output).unwrap() as usize;
                    assert_eq!(&output[..len], encode(&o));
                    assert_eq!(len,r.position());
                    assert!(output[len..].iter().all(|&v| v==0xa5));
                }
                assert_eq!((k.fresh,k.edited as usize,k.targeted as usize),
                           (o.fresh,o.edited.len(),o.targeted.len()), "saved i={i} {src:02x?}");
                assert!(ids[..o.edited.len()+o.targeted.len()].iter()
                        .eq(o.edited.iter().chain(&o.targeted)), "saved i={i} {src:02x?}");
                (0, 0)
            }
            Err(e) => failure(e, false),
        };
        assert_eq!((k.code, k.at as usize, k.pos as usize), (code, at, r.position()),
                   "saved i={i} {src:02x?}");
        totals[code as usize] += 1;
    }
    let outcomes = &totals[..if blob {5} else {4}];
    assert!(outcomes.iter().all(|&n| n>0));
    println!("{} {outcomes:?}", if blob {"saved"} else {"owed"});
}

fn main() {
    println!("seed {SEED}");
    saved(true);
    saved(false);
    impacts();
    rows::<MotionKind>(0);
    rows::<CcdMode>(1);
    rows::<EntityKey>(2);
    rows::<RigidBody2D>(3);
    rows::<RigidBody3D>(4);
    rows::<Velocity2D>(5);
    rows::<Velocity3D>(6);
    rows::<Forces2D>(7);
    rows::<Forces3D>(8);
    rows::<MassProps2D>(9);
    rows::<MassProps3D>(10);
    rows::<Material>(11);
    rows::<ShapeRef>(12);
    rows::<KinematicTarget>(13);
    rows::<Gravity2D>(14);
    rows::<Gravity3D>(15);
    rows::<PhysicsConfig>(16);
    rows::<Limits>(17);
    rows::<ManifoldKey>(18);
    rows::<ManifoldMeta2D>(19);
    rows::<ManifoldImpulse2D>(20);
    rows::<ManifoldMeta3D>(21);
    rows::<ManifoldImpulse3D>(22);
    rows::<Joint2D>(23);
    rows::<Joint3D>(24);
    rows::<JointImpulse2D>(25);
    rows::<JointImpulse3D>(26);
    rows::<Pair>(27);
    rows::<Impact>(28);
    rows::<RebuildState>(29);
    rows::<AcceptedSettings>(30);
    rows::<SolverDiagnostics>(31);
    rows::<RollingResistance>(32);
}

fn impacts() {
    let mut seed = SEED ^ 59;
    let mut totals = [0u32;5];
    let mut words = [0u32; 48];
    let mut rows = words;
    let mut tmp = words;
    let mut bytes = [0u8; 197];
    for i in 0..SAMPLES {
        let n = (i / 32) % 5;
        let mut end = 4 + 48*n;
        bytes[..4].copy_from_slice(&u32::try_from(n).unwrap().to_le_bytes());
        for j in 0..n {
            let mut e = [0u32;12];
            e[0] = u32::try_from(j).unwrap();
            e[1] = (next(&mut seed) as u32) % (1f32.to_bits()+1);
            e[2] = 1;
            e[4] = 2;
            for k in [3,5,6,7,8,9,10] {e[k] = next(&mut seed) as u32;}
            e[11] = 1f32.to_bits();
            if j == 0 {
                match i%16 {
                    0 => e[11] = 0x80000000,
                    1 => e[4] = 0,
                    2 => e[1] = 0x80000000,
                    3 => e[11] = 0,
                    4 => e[0] = 9,
                    5 => e[10] = 0x80000000,
                    6 => e[11] = 0x7f800000,
                    7 => e[1] = 0x3f800001,
                    _ => {}
                }
            }
            for (k,v) in e.iter().enumerate(){
                let at = 4 + j*48 + k*4;
                bytes[at..at+4].copy_from_slice(&v.to_le_bytes());
            }
        }
        match (i/16)%6 {
            0 => end = (next(&mut seed) as usize)%end,
            1 => end -= 1,
            2 => bytes[..4].fill(255),
            3 => end += 1,
            _ => {}
        }
        let src = &bytes[..end];
        let mut r = Reader::new(src);
        let k = ffi::pc_impact_read(src,&mut words,&mut rows,&mut tmp)
            .unwrap_or_else(|e| panic!("impacts i={i} {src:02x?} {e:?}"));
        let (code,at) = match Impacts::decode(&mut r) {
            Ok(v) => {
                let mut encoded=(k.written/12).to_le_bytes().to_vec();
                for w in &rows[..k.written as usize]{encoded.extend(w.to_le_bytes());}
                assert_eq!(encoded,encode(&v),"impacts i={i} {src:02x?}");
                (0,0)
            }
            Err(DecodeError::End{at}) => (1,at),
            Err(DecodeError::Invalid{at,what}) => (match what {
                "a count within the bytes"=>2,
                "expected canonical impact impulse"=>3,
                "expected canonical ordered impacts"=>4,
                _=>panic!("impacts i={i} {src:02x?} {what}"),
            },at),
            Err(e)=>panic!("impacts i={i} {src:02x?} {e:?}"),
        };
        assert_eq!((k.code,k.at as usize,k.pos as usize),(code,at,r.position()),"impacts i={i} {src:02x?}");
        totals[code as usize]+=1;
    }
    assert!(totals.iter().all(|&n|n>0));
    println!("impacts {totals:?}");
}
