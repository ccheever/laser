use exact_game_data::{Data, DecodeError, Reader, Writer};
use exact_game_math::Vec3 as V;
use exact_game_physics_3d::TriMesh3D;

fn emit(data: &[u8]) {
    for b in data {
        print!("{b:02x}");
    }
    println!();
}

fn sample(bytes: &[u8]) {
    let mut reader = Reader::new(bytes);
    reader.take(3).unwrap();
    let (code, loc, why) = match TriMesh3D::decode(&mut reader) {
        Ok(mesh) => {
            let mut saved = Writer::new();
            mesh.encode(&mut saved);
            assert_eq!(saved.as_bytes(), &bytes[3..reader.position()]);
            (0, 0, 0)
        }
        Err(DecodeError::End { at }) => (1, at, 0),
        Err(DecodeError::Invalid { at, what }) => {
            let reason = match what {
                "a count within the bytes" => 3,
                "invalid sealed topology" => 0x5033,
                _ => panic!("unexpected invalid: {what}"),
            };
            (2, at, reason)
        }
        Err(other) => panic!("{other:?}"),
    };
    let mut record = Vec::new();
    for word in [code, loc, why, reader.position()] {
        record.extend((word as u32).to_le_bytes());
    }
    record.extend(bytes);
    emit(&record);
}

fn main() {
    let mut header = Writer::new();
    TriMesh3D::shape().encode(&mut header);
    emit(header.as_bytes());
    let mut first = true;
    for line in include_str!("tables.txt").lines() {
        let mut words = line.split_whitespace().skip(1);
        let [n, t, status]: [usize; 3] = std::array::from_fn(|_| words.next().unwrap().parse().unwrap());
        if t > 16 || 2 + 3 * (n + t) > 128 || 12 + 4 * n + 33 * t > 640 {
            continue;
        }
        let mut data = words.map(|x| u32::from_str_radix(x, 16).unwrap());
        let vertices: Vec<_> = (0..n).map(|_| {
            let [x, y, z] = std::array::from_fn(|_| f32::from_bits(data.next().unwrap()));
            V::new(x, y, z)
        }).collect();
        let triangles: Vec<[u32; 3]> = (0..t).map(|_| std::array::from_fn(|_| data.next().unwrap())).collect();
        let mut w = Writer::new();
        w.raw(&[77, 42, 31]);
        vertices.encode(&mut w);
        triangles.encode(&mut w);
        let mut bytes = w.into_bytes();
        sample(&bytes);
        if first && status == 0 && t == 1 && n == 3 {
            for i in 3..bytes.len() {
                sample(&bytes[..i]);
            }
            for i in 3..bytes.len() {
                let mut changed = bytes.clone();
                changed[i] ^= 0x80;
                sample(&changed);
            }
            for (pos, count) in [(3, u32::MAX), (3, 4), (43, u32::MAX), (43, 2)] {
                let mut changed = bytes.clone();
                changed[pos..pos+4].copy_from_slice(&count.to_le_bytes());
                sample(&changed);
            }
            bytes.extend([42, 13, 9]);
            sample(&bytes);
            first = false;
        }
    }
    assert!(!first);
}
