// Reproducible mixed valid and invalid topology streams for the native decoder.
use exact_game_data::{Data, DecodeError, Reader, Writer};
use exact_game_physics_3d::ConvexHull3D;
use group_bridge as k;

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
    for case in 0..1_000_000 {
        bytes.clear();
        let at = (rng.word() & 7) as usize;
        bytes.resize(at, 0xcd);
        let scale = 0.05 + (rng.word() % 400) as f32 / 64.;
        let offset = [0, 1, 2].map(|_| rng.word() as i32 as f32 * 1e-8);
        let x = scale;
        let y = scale * 0.75;
        let z = scale * 1.5;
        let mut v = vec![[0., 0., 0.], [x, 0., 0.], [0., y, 0.], [0., 0., z]];
        let mut fs = vec![
            vec![0u32, 2, 1],
            vec![0, 1, 3],
            vec![0, 3, 2],
            vec![1, 2, 3],
        ];
        if rng.word() & 1 != 0 {
            v = vec![
                [0., 0., 0.],
                [x, 0., 0.],
                [0., y, 0.],
                [x, y, 0.],
                [0., 0., z],
                [x, 0., z],
                [0., y, z],
                [x, y, z],
            ];
            fs = vec![
                vec![0, 4, 6, 2],
                vec![1, 3, 7, 5],
                vec![0, 1, 5, 4],
                vec![2, 6, 7, 3],
                vec![0, 2, 3, 1],
                vec![4, 5, 7, 6],
            ];
        }
        for _ in 0..rng.word() % 4 {
            v.push([x * 0.125, y * 0.25, z * 0.5]);
        }
        let n = v.len() as u32;
        bytes.extend(n.to_le_bytes());
        for p in v {
            for i in 0..3 {
                bytes.extend((p[i] + offset[i]).to_le_bytes());
            }
        }
        let split = bytes.len();
        bytes.extend((fs.len() as u32).to_le_bytes());
        let mut lengths = vec![at, split];
        let mut indices = Vec::new();
        for f in fs {
            lengths.push(bytes.len());
            bytes.extend((f.len() as u32).to_le_bytes());
            for id in f {
                indices.push(bytes.len());
                bytes.extend(id.to_le_bytes());
            }
        }
        let p = at + rng.word() as usize % (bytes.len() - at);
        let b = lengths[rng.word() as usize % lengths.len()];
        let coord = at + 4 + 4 * (rng.word() % (3 * n)) as usize;
        let face = indices[rng.word() as usize % indices.len()];
        match case % 16 {
            0 => bytes.truncate(p),
            1 => bytes[b..b + 4].copy_from_slice(&u32::MAX.to_le_bytes()),
            2 => bytes[b..b + 4].fill(0),
            3 => bytes[p] = (case / 16) as u8,
            4 => bytes[coord..coord + 4].copy_from_slice(&rng.word().to_le_bytes()),
            5 => bytes[coord..coord + 4].copy_from_slice(&f32::NAN.to_le_bytes()),
            6 => bytes[face..face + 4].copy_from_slice(&n.to_le_bytes()),
            7 => bytes[face..face + 4].copy_from_slice(&(rng.word() % n).to_le_bytes()),
            8 => bytes.extend(rng.word().to_le_bytes()),
            9 => bytes[b..b + 4].copy_from_slice(&(rng.word() % 40).to_le_bytes()),
            10 => bytes[split + 4..].fill(0),
            11 => bytes[at + 4..split].fill(0),
            12 => bytes[coord..coord + 4].copy_from_slice(&(-0.0f32).to_le_bytes()),
            13 => bytes.truncate(split + (rng.word() % 4) as usize),
            14 => {
                for byte in &mut bytes[at..] {
                    *byte = rng.word() as u8;
                }
            }
            _ => {}
        }
        let mut r = Reader::new(&bytes);
        r.take(at).unwrap();
        let answer = ConvexHull3D::decode(&mut r);
        let got = k::p3_hull_decode(&bytes, at as u32, &mut packed, &mut store, &mut work)
            .unwrap_or_else(|e| panic!("case {case}: {bytes:02x?} {e:?}"));
        let (code, where_at, why, bucket) = match answer {
            Ok(value) => {
                assert_eq!(got.code, 0, "case {case}: {bytes:02x?}");
                w.clear();
                value.encode(&mut w);
                let end = k::p3_hull_encode(&store, &mut output[..r.position()], at as u32).unwrap()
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
