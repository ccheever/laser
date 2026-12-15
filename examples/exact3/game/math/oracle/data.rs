use crate::{ffi as k, m};
use exact_game_data::{About, Data, DecodeError, Form, Reader, SavedField, Shape, Writer};
use m::{Lerp, Pose, Quat, Vec2, Vec3};

fn record<T: Data + SavedField>(kind: u32) {
    let Shape::Record(shape) = T::shape() else {
        panic!()
    };
    let About::Record(name, fields) = T::about() else {
        panic!()
    };
    let names = "Vec2Vec3QuatPosexyzwtranslationrotationscale";
    let s = k::gm_shape(kind).unwrap();
    assert!(s.valid && T::INLINE);
    assert_eq!(s.id, shape.id);
    assert_eq!(&names[s.name as usize..s.name as usize + 4], shape.name);
    assert_eq!(name, shape.name);
    assert_eq!(s.fields as usize, shape.fields.len());
    for (i, field) in shape.fields.iter().enumerate() {
        let f = k::gm_field(kind, i as u32).unwrap();
        assert_eq!(f.tag, field.tag);
        assert!(field.default.is_none());
        assert_eq!(
            &names[f.name as usize..(f.name + f.length) as usize],
            field.name
        );
        let child = match &field.shape {
            Shape::F32 => 0,
            Shape::Record(r) => r.fields.len() as u32,
            _ => panic!(),
        };
        assert_eq!(f.child, child);
        let a = k::gm_about(kind, i as u32).unwrap();
        assert_eq!(a.named, fields.form == Form::Named);
        assert_eq!(a.told as usize, fields.fields.len());
        assert_eq!(a.child, child);
        let told = fields.fields.get(i);
        let default = told.and_then(|t| t.default);
        assert_eq!(a.has_default, default.is_some());
        if let Some(encode) = default {
            let mut w = Writer::new();
            encode(&mut w);
            let mut b = [0xcc; 20];
            let result = k::gm_default_bytes(i as u32, &mut b).unwrap();
            assert_eq!(result.status, 0);
            assert_eq!(&b[..result.at as usize], w.as_bytes());
            assert_eq!(b[result.at as usize], 0xcc);
        }
    }
    let mut seed = 0x4238a9u32;
    let n = kind as usize * 4;
    for j in 0..256 {
        let raw: [u32; 10] = std::array::from_fn(|i| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            if j == 0 {
                [0x80000000, 0xff800001, 1, 0x7fa01234][i % 4]
            } else {
                seed
            }
        });
        let bytes: Vec<_> = raw.iter().flat_map(|w| w.to_le_bytes()).collect();
        for len in 0..=n {
            let mut r = Reader::new(&bytes[..len]);
            let result = T::decode(&mut r);
            let mut dst = [0xaaaaaaaa; 11];
            let read = k::gm_decode(kind, &bytes[..len], &mut dst).unwrap();
            assert_eq!(read.at as usize, r.position());
            assert_eq!(read.end as usize, len);
            let mut out = [0xbb; 41];
            let write = k::gm_encode(kind, &raw, &mut out[..len]).unwrap();
            if len < n {
                assert!(matches!(result,Err(DecodeError::End{at}) if at==len));
                assert_eq!((read.status, write.status), (1, 2));
                assert_eq!(dst, [0xaaaaaaaa; 11]);
                assert_eq!(out, [0xbb; 41]);
            } else {
                assert_eq!((read.status, write.status), (0, 0));
                assert_eq!(&dst[..kind as usize], &raw[..kind as usize]);
                assert_eq!(dst[kind as usize], 0xaaaaaaaa);
                let want = exact_game_data::encode(&result.unwrap());
                assert_eq!(&out[..write.at as usize], want);
                assert_eq!(out[n], 0xbb);
                let mut typed = [0; 40];
                let w = match kind {
                    2 => k::gm_v2_encode(k::gm_v2_value(&raw).unwrap(), &mut typed),
                    3 => k::gm_v3_encode(k::gm_v3_value(&raw).unwrap(), &mut typed),
                    4 => k::gm_q_encode(k::gm_q_value(&raw).unwrap(), &mut typed),
                    _ => k::gm_pose_encode(&k::gm_pose_value(&raw).unwrap(), &mut typed),
                }
                .unwrap();
                assert_eq!(&typed[..w.at as usize], want);
            }
        }
    }
}

pub fn check() {
    assert_eq!(std::mem::size_of::<k::GMPose>(), 40);
    record::<Vec2>(2);
    record::<Vec3>(3);
    record::<Quat>(4);
    record::<Pose>(10);
    let mut bytes = [0, 255, 127, 240];
    let target = [255, 0, 128, 240];
    let want = bytes.lerp(target, 0.5);
    assert!(k::gm_array_u8(&mut bytes, &target, 0.5).unwrap());
    assert_eq!(bytes, want);
    assert!(!k::gm_array_u8(&mut bytes, &target[..3], 0.5).unwrap());
    assert_eq!(bytes, want);
    let v = Pose::IDENTITY;
    let w = Pose {
        translation: Vec3::ONE,
        rotation: Quat::from_axis_angle(Vec3::Z, 4.0),
        scale: Vec3::ZERO,
    };
    let flat = |p: Pose| {
        exact_game_data::encode(&p)
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
            .collect::<Vec<_>>()
    };
    let mut a = flat(v).repeat(2);
    let b = flat(w).repeat(2);
    assert!(!k::gm_array_pose(&mut a[..19], &b[..19], 0.5).unwrap());
    assert_eq!(a, flat(v).repeat(2));
    assert!(k::gm_array_pose(&mut a, &b, 0.5).unwrap());
    assert_eq!(a, flat(v.lerp(w, 0.5)).repeat(2));
    let mut q = flat(v)[3..7].to_owned();
    assert!(k::gm_array_q(&mut q, &b[3..7], 0.5).unwrap());
    assert_eq!(q, a[3..7]);
    println!("4 record schemas, 20480 codec windows and array checks passed");
}
