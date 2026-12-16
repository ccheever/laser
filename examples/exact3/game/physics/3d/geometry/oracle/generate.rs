// Reproducible mixed valid and invalid topology streams for the native decoder.
use exact_game_data::{Data, DecodeError, Reader, Writer};
use exact_game_physics_3d::Shapes3D;
use group_bridge as k;
use k::bank;
include!("replay.rs");

struct Random(u64);
impl Random {
    fn word(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
}

fn main() {
    let mut rng = Random(0xb7ef_2049);
    let mut bytes = Vec::new();
    let mut output = [0u8; 2048];
    let mut packed = [0u32; 512];
    let mut store = vec![0u32; 8192];
    let mut work = [0u32; 1024];
    let mut counts = [0usize; 4];
    let mut w = Writer::new();
    let mut bank_copy=vec![0;store.len()];
    for case in 0..1_000_000 {
        bytes.clear();
        let at = (rng.word() & 7) as usize;
        bytes.resize(at, 0xcd);
        let scale = 0.05 + (rng.word() % 400) as f32 / 64.;
        let offset = [0, 1, 2].map(|_| rng.word() as i32 as f32 * 1e-8);
        let x = scale;
        let y = scale * 0.75;
        let z = scale * 1.5;
        let mut lengths=Vec::new();
        let mut indices=Vec::new();
        for mesh in [false,true] {
            lengths.push(bytes.len());
            let count=rng.word()%4;
            bytes.extend(count.to_le_bytes());
            for _ in 0..count {
                let v=[[0.,0.,0.],[x,0.,0.],[0.,y,0.],[0.,0.,z]];
                lengths.push(bytes.len());
                bytes.extend(4u32.to_le_bytes());
                for p in v {
                    for i in 0..3 {
                        bytes.extend((p[i]+offset[i]).to_le_bytes());
                    }
                }
                let faces=[[0u32,2,1],[0,1,3],[0,3,2],[1,2,3]];
                lengths.push(bytes.len());
                let n=if mesh { 1+rng.word()%4 } else { 4 };
                bytes.extend(n.to_le_bytes());
                for f in &faces[..n as usize] {
                    if !mesh {
                        lengths.push(bytes.len());
                        bytes.extend(3u32.to_le_bytes());
                    }
                    for i in f {
                        indices.push(bytes.len());
                        bytes.extend(i.to_le_bytes());
                    }
                }
            }
        }
        let p=at+rng.word() as usize%(bytes.len()-at);
        let b=lengths[rng.word() as usize%lengths.len()];
        match case%12 {
            0..=2 => bytes.truncate(p),
            3 => bytes[b..b+4].copy_from_slice(&rng.word().to_le_bytes()),
            4 => bytes[b..b+4].copy_from_slice(&(rng.word()%12).to_le_bytes()),
            5 => bytes[p]^=1<<(rng.word()%8),
            6 if !indices.is_empty() => {
                let i=indices[rng.word() as usize%indices.len()];
                bytes[i..i+4].copy_from_slice(&(rng.word()%16).to_le_bytes());
            }
            7 => bytes[at..].iter_mut().for_each(|b| *b=rng.word() as u8),
            8 => bytes.extend(rng.word().to_le_bytes()),
            _ => {}
        }
        let mut r = Reader::new(&bytes);
        r.take(at).unwrap();
        let answer = Shapes3D::decode(&mut r);
        let got = k::p3_shapes_decode(&bytes, at as u32, &mut packed, &mut store, &mut work)
            .unwrap_or_else(|e| panic!("case {case}: {bytes:02x?} {e:?}"));
        let (code, where_at, why, bucket) = match answer {
            Ok(value) => {
                assert_eq!(got.code, 0, "case {case}: {bytes:02x?}");
                round_trip(&store,&mut bank_copy);
                w.clear();
                value.encode(&mut w);
                let end = k::p3_shapes_encode(&bank_copy, &mut output[..r.position()], at as u32).unwrap()
                    as usize;
                assert_eq!(end, r.position(), "case {case}: {bytes:02x?}");
                assert_eq!(&output[at..end], w.as_bytes(), "case {case}: {bytes:02x?}");
                (0, 0, 0, 0)
            }
            Err(DecodeError::End { at }) => (1, at, 0, 1),
            Err(DecodeError::Invalid {
                at,
                what: "a count within the bytes",
            }) => (2, at, 3, 2),
            Err(DecodeError::Invalid {
                at,
                what: "invalid sealed topology",
            }) => (2, at, 0x5033, 3),
            Err(e) => panic!("case {case}: {bytes:02x?} {e:?}"),
        };
        assert_eq!(
            (got.code, got.at as usize, got.why, got.pos as usize),
            (code, where_at, why, r.position()),
            "case {case}: {bytes:02x?}"
        );
        counts[bucket] += 1;
    }
    println!("{counts:?}");
}
