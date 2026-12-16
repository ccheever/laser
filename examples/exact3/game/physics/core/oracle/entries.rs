// Extra public calls shared by the stock and instrumented scratch workspaces.
use exact_game_math::Vec3;
use exact_game_physics_core::{math, wide, Batches};

#[test]
fn entry_boundaries() {
    let mut b = Batches::default();
    assert!(b.is_empty());
    assert_eq!(b.held_bytes(),0);
    b.colour(1, [(0, [Some(0), None])].into_iter());
    assert!(!b.is_empty());
    assert_eq!(b.batch(0), &[0]);
    assert!(std::panic::catch_unwind(|| b.batch(1)).is_err());
    let o = Vec3::new(0., 0., 0.);
    let x = Vec3::new(1., 0., 0.);
    let p = Vec3::new(2., 3., 4.);
    assert_eq!(wide::from_segment(p, [o, o]), p);
    assert_eq!(wide::from_segment(p, [o, x]), Vec3::new(1., 3., 4.));
    for f in [math::det_min, math::det_max, math::combine_restitution] {
        for args in [(f32::NAN, 0.), (0., f32::NAN)] {
            assert!(std::panic::catch_unwind(|| f(args.0, args.1)).is_err());
        }
    }
}

#[test]
fn read_impact_list() {
    use exact_game_data::{encode, Data, Reader};
    use exact_game_physics_core::Impacts;
    let mut words = [0u32; 13];
    words[0] = 1;
    words[5] = 1;
    words[12] = 1f32.to_bits();
    let bytes = words.map(u32::to_le_bytes).concat();
    let mut r = Reader::new(&bytes);
    let value = Impacts::decode(&mut r).unwrap();
    assert_eq!(encode(&value), bytes);
    assert_eq!(r.position(), bytes.len());
}

#[test]
fn boundary_keys() {
    use exact_game_physics_core::{boundary, EntityKey, Pair};
    let p = Pair {
        low: EntityKey {
            index: 1,
            generation: 2,
        },
        high: EntityKey {
            index: 3,
            generation: 4,
        },
    };
    use exact_game_physics_core::{BodyDefinition, Motion, CcdMode};
    let mut body = BodyDefinition::<f32,f32,()>::new(Motion::Static, exact_game_math::Pose::IDENTITY);
    assert_eq!(body.ccd_mode(), CcdMode::SPECULATIVE);
    body.swept = true;
    assert_eq!(body.ccd_mode(), CcdMode::SWEPT);
    assert_eq!(boundary::counting_bytes(4,5,6,true),68);
    assert_eq!(boundary::counting_bytes(4,5,6,false),16);
    let mut neighbors = boundary::ColdNeighbors::default();
    assert_eq!(neighbors.seek(p, 7, |ids| ids.extend([3,4,5]), |_| true),
               (3,Some((3,Some(4)))));
    let k = boundary::key(p, 7, 8);
    assert_eq!(
        (k.low, k.high, k.low_subshape, k.high_subshape),
        (p.low, p.high, 7, 8)
    );
    let t = boundary::touching(p);
    assert_eq!(
        (t.low, t.high, t.low_subshape, t.high_subshape),
        (p.low, p.high, u32::MAX, 0)
    );
}

#[test]
fn reused_batches() {
    let mut b = Batches::default();
    b.colour(2, (0..2).map(|i| (i, [Some(0), None])));
    b.colour(2, [(0, [None, None]); 2].into_iter());
    assert_eq!((b.len(), b.work()), (1, 10));
    assert_eq!(b.batch(0), &[0, 0]);
    b.colour(1, (0..5).map(|i| (i, [Some(0), None])));
    b.colour(6, [(0, [None, None]); 4].into_iter());
    assert_eq!(b.batch(0), &[0; 4]);
    for rows in [
        [(0, [Some(0), None]); 2],
        [(0, [Some(u32::MAX as usize), None]); 2],
    ] {
        assert!(
            std::panic::catch_unwind(|| Batches::default().colour(1, rows.into_iter())).is_err()
        );
    }
}

#[test]
fn retained_ids() {
    use exact_game_physics_core::Owed;
    let mut o = Owed::default();
    let base = std::mem::size_of::<Owed>() as u64;
    assert_eq!(o.retained(), base);
    o.edited = vec![1, 2];
    o.targeted = vec![3];
    assert_eq!(o.retained(), base + 12);
}

#[test]
fn direct_geometry() {
    use exact_game_physics_core::query::geometry::*;
    let origin = Point([0.; 3]);
    let far = Point([4., 0., 0.]);
    let a = Convex::rounded(vec![origin], 1.);
    let b = Convex::rounded(vec![far], 1.);
    let mut work = Work::default();
    work.feature();
    #[cfg(debug_assertions)]
    assert_eq!(work.counts.feature_tests,1);
    let mut work = Work::default();
    let near = a.nearest(far, &mut work);
    assert_eq!(near.travel, 3.);
    assert_eq!(near.point.0, [1., 0., 0.]);
    assert_eq!(near.normal.0, [1., 0., 0.]);
    let hit = sweep(&a, &b, far, &mut work).unwrap();
    assert_eq!(hit.travel, 0.5);
    assert!(sweep(&a, &b, origin, &mut work).is_none());
    #[cfg(debug_assertions)]
    assert!(work.counts.feature_tests > 0);
}

#[test]
fn query_edges() {
    use exact_game_math::Pose;
    use exact_game_physics_core::{
        query::{geometry::*, request::*},
        *,
    };
    let z = Vec3::ZERO;
    let point = Request::new(
        Query::OverlapPoint(Vec3::new(-0., 1., -0.)),
        false,
        |_, _| unreachable!(),
    )
    .unwrap();
    let sign = if cfg!(target_arch = "aarch64") {
        0x80000000
    } else {
        0
    };
    assert_eq!(point.bounds.min.x.to_bits(), sign);
    let q = Query::OverlapRegion {
        min: Vec3::new(0., 0., 2.),
        max: Vec3::new(1., 1., 1.),
    };
    assert!(matches!(
        Request::new(q, false, |_, _| unreachable!()),
        Err(StepError::Invalid("query region"))
    ));
    assert!(Request::new(q, true, |_, _| unreachable!()).is_ok());
    let q = Query::Sweep {
        shape: ShapeSource::convex(0),
        pose: Pose::IDENTITY,
        delta: Vec3::new(f32::MAX, 6.0e30, 0.),
    };
    assert!(Request::new(q, false, |_, _| Ok(Convex::rounded(
        vec![Point([-f64::from(f32::MAX) * 0.5, 0., 0.])],
        0.
    )))
    .is_ok());
    let key = EntityKey {
        index: 5,
        generation: 1,
    };
    let old = QueryHit {
        collider: key,
        body: key,
        point: z,
        normal: z,
        distance: 1.,
        fraction: 0.,
    };
    for budget in [1, 2] {
        let mut hits = vec![old];
        retain(
            &mut hits,
            QueryHit {
                point: Vec3::X,
                ..old
            },
            budget,
        );
        assert_eq!(hits.len(), budget);
        assert_eq!(hits[0].point, Vec3::X);
    }
}

#[test]
fn math_operations() {
    use exact_game_math::{Pose, Quat, Vec2};
    use math::*;
    let q = Pose::IDENTITY.rotation;
    let xy = Vec2::new(1., 0.);
    check_subnormals().unwrap();
    assert_eq!(check_finite(1.).unwrap(), 1.);
    assert_eq!(check_vec2(xy).unwrap(), xy);
    assert_eq!(check_vec3(Vec3::X).unwrap(), Vec3::X);
    assert_eq!(canonical_quat(q).unwrap(),q);
    for (y, z, expected_y, expected_z) in [(0.6, -0.6, 0.6f32, -0.6f32), (0., -0.6, 0., 0.6)] {
        let raw = Quat { x: 0., y, z, w: 0. };
        for out in [
            canonical_quat(raw).unwrap(),
            check_pose(Pose {
                rotation: raw,
                ..Pose::IDENTITY
            })
            .unwrap()
            .rotation,
        ] {
            assert_eq!(
                [out.x, out.y, out.z, out.w].map(f32::to_bits),
                [0., expected_y, expected_z, 0.].map(f32::to_bits)
            );
        }
    }
    check_pose(Pose::IDENTITY).unwrap();
    assert_eq!(
        orthonormal(Quat {
            w: f32::from_bits(0x3f800002),
            ..q
        })
        .w
        .to_bits(),
        0x3f800002
    );
    assert_eq!(rotation_about_axis(Vec3::X, 0.).w, 1.);
    assert_eq!(gravity_bucket(Vec3::ZERO, Vec3::Y, 1.).unwrap(),0);
    assert_eq!(norm_zero(-0.).to_bits(), 0);
    assert_eq!(det_min(3., 2.), 2.);
    assert_eq!(det_max(3., 2.), 3.);
    assert_eq!(combine_restitution(3., 2.), 3.);
    assert_eq!(combine_friction(2., 2.), 2.);
    assert_eq!(tangent_2d(xy).y, 1.);
    assert_eq!(clamp_ordered(3., 1., 2.), 2.);
    assert_eq!(SoftCoeffs::compute(1., 0., 0.).mass_scale, 1.);
    assert_eq!(joint_coefficients(0.1, 1., 1., 1.).unwrap().mass_scale, SoftCoeffs::compute(0.1,1.,1.).mass_scale);
    assert_eq!(contact_bias(-3., 1., 0., 1., 1., 1., (1., false)), -1.);
    assert_eq!(support_chord_error(1.,0.,-1.,0.,[(0.,-1.);2]).to_bits(),0x80000000);
    assert_eq!(support_chord_error(1., 1., 0., 1., [(0., 0.); 2]), 1.);
}

#[test]
fn lane_operations() {
    use exact_game_physics_core::lanes::*;
    let a = each(|i| i as f32);
    let b = F::splat(2.);
    let m = mask(|i| i < 2);
    assert_eq!(a.0, [0.,1.,2.,3.]);
    assert_eq!(b.0, [2.;4]);
    assert_eq!(m, [u32::MAX,u32::MAX,0,0]);
    assert_eq!((-a).0, [0.,-1.,-2.,-3.]);
    assert_eq!(a.le(b),[u32::MAX,u32::MAX,u32::MAX,0]);
    assert_eq!(a.div_on(m,b).0,[0.,0.5,2.,3.]);
    assert_eq!(up(a, b).0, [2., 2., 2., 3.]);
    assert_eq!(low(a, b).0, [0., 1., 2., 2.]);
    assert_eq!(select(m, a, b).0, [0., 1., 2., 2.]);
    assert_eq!(and(m, not(m)), [0; 4]);
    assert_eq!(or(m, not(m)), [u32::MAX; 4]);
    assert_eq!(a.lt(b), m);
    assert_eq!(a.ge(b), not(m));
    assert_eq!(a.gt(b), not(a.le(b)));
    assert_eq!(a.eq(b), [0, 0, u32::MAX, 0]);
    assert_eq!((a + b - b).0, a.0);
    assert_eq!((-a * b / b).0, (-a).0);
    assert_eq!(a.div_on(m, b).0[1], 0.5);
    assert!(below(1., 2.));
    let tiny = F([f32::from_bits(1); 4]);
    let y = F([0.; 4]).contact_bias(
        F([-1.; 4]),
        F([1.297; 4]),
        tiny,
        tiny,
        F([1.213; 4]),
        (F([f32::INFINITY; 4]), [0; 4]),
    );
    let expected = if cfg!(target_arch = "aarch64") {
        0
    } else {
        0x80000000
    };
    assert_eq!(y.0.map(f32::to_bits), [expected; 4]);
}

#[test]
fn settings_operations() {
    use exact_game_physics_core::{Limits, PhysicsConfig};
    let l = Limits::default();
    assert_eq!(l.max_bodies,0);
    let sized=Limits::sized(4, 6, 4);
    assert_eq!(sized.max_bodies,4);
    sized.validate().unwrap();
    assert_eq!(PhysicsConfig::default().dt,1./60.);
    PhysicsConfig::default().validate(&l).unwrap();
}

#[test]
fn fixed_rows() {
    use exact_game_data::{encode, Data, Reader};
    use exact_game_physics_core::*;
    fn rows<T: Default + Data>() {
        let bytes = encode(&T::default());
        assert_eq!(bytes, encode(&T::default()));
        let mut r = Reader::new(&bytes);
        let value = T::decode(&mut r).unwrap();
        assert_eq!(r.position(), bytes.len());
        assert_eq!(encode(&value), bytes);
    }
    rows::<MotionKind>();
    rows::<CcdMode>();
    rows::<EntityKey>();
    rows::<RigidBody2D>();
    rows::<RigidBody3D>();
    rows::<Velocity2D>();
    rows::<Velocity3D>();
    rows::<Forces2D>();
    rows::<Forces3D>();
    rows::<MassProps2D>();
    rows::<MassProps3D>();
    rows::<Material>();
    rows::<ShapeRef>();
    rows::<KinematicTarget>();
    rows::<Gravity2D>();
    rows::<Gravity3D>();
    rows::<PhysicsConfig>();
    rows::<Limits>();
    rows::<ManifoldKey>();
    rows::<ManifoldMeta2D>();
    rows::<ManifoldImpulse2D>();
    rows::<ManifoldMeta3D>();
    rows::<ManifoldImpulse3D>();
    rows::<Joint2D>();
    rows::<Joint3D>();
    rows::<JointImpulse2D>();
    rows::<JointImpulse3D>();
    rows::<Pair>();
    rows::<Impact>();
    rows::<RebuildState>();
    rows::<AcceptedSettings>();
    rows::<SolverDiagnostics>();
    rows::<RollingResistance>();
}

#[test]
fn direct_owed() {
    use exact_game_data::{encode, fnv1a, About, Data, DecodeError, Named, Reader, Wire};
    use exact_game_physics_core::{read_saved, Owed};
    assert!(matches!(Owed::about(), About::Record("Owed", _)));
    assert_eq!(Owed::NAME, "exact.physics.owed");
    let v = Owed { fresh: true, edited: vec![0, 55, u32::MAX], targeted: vec![9] };
    let mut copy = v.clone();
    assert_eq!(v, copy);
    copy.edited[0] = 88;
    assert_eq!(v.edited[0], 0);
    assert_eq!(encode(&Owed::default()), [0; 9]);
    for value in [Owed::default(), v] {
        let mut bytes = vec![55];
        bytes.extend(encode(&value));
        bytes.push(77);
        for skip in [false, true] {
            let mut r = Reader::new(&bytes);
            r.u8().unwrap();
            if skip { Owed::skip(&mut r).unwrap() }
            else { assert_eq!(Owed::decode(&mut r).unwrap(), value) }
            assert_eq!(r.rest(), &[77]);
        }
    }
    assert_eq!(read_saved(&mut Reader::new(&[])).unwrap(), Owed::default());
    assert!(matches!(Owed::decode(&mut Reader::new(&[])), Err(DecodeError::End { at: 0 })));
    for skip in [false, true] {
        let mut r = Reader::new(&[1,255,0,0,0,0]);
        r.u8().unwrap();
        let result = if skip { Owed::skip(&mut r) } else { Owed::decode(&mut r).map(drop) };
        assert!(matches!(result, Err(DecodeError::Invalid {at: 1, what: "a bool"})));
        assert_eq!(r.position(),2);
    }
    let mut wire = Wire::default();
    wire.record(fnv1a(Owed::NAME.as_bytes()), &[2,0,1]);
    let bytes = [1,0,0,0, 42,0,0,0, 1, 0,0,0,0, 33];
    let mut r = Reader::evolving(&bytes,&wire);
    assert_eq!(read_saved(&mut r).unwrap(), Owed { fresh:true, edited:vec![], targeted:vec![42] });
    assert_eq!(r.rest(), &[33]);
}

#[test]
fn wide_operations() {
    use exact_game_math::Pose;
    use wide::{Anchor, Point, SupportAxis};
    let x = Point([1.,0.,0.]);
    let z = Point([0.,0.,-1.]);
    assert_eq!(wide::lower(0.25),0.25);
    assert_eq!(x.dot(z),0.);
    assert_eq!(x.length(),1.);
    assert_eq!(x.unit(),x);
    assert_eq!(Anchor::principal(z),z);
    let pose = Pose::IDENTITY;
    assert_eq!(wide::rotate_unit(pose.rotation,z),z);
    let axis=SupportAxis::new(pose, Vec3::ZERO, x);
    assert_eq!(axis.direction,x);
    let projected=axis.through(pose);
    assert_eq!(projected.direction,x);
}

#[test]
fn joint_callbacks() {
    use exact_game_physics_core::{boundary::JointRead,EntityKey,Joint2D,StepError};
    let row=|index,generation| (EntityKey{index,generation}.to_entity(),Joint2D::default());
    let a=row(4,1);
    let b=row(7,1);
    let c=row(4,2);
    let d=row(2,1);
    for stop in 0..=4 {
        let mut list=vec![a,b];
        let mut events=Vec::new();
        let mut emit=|e:exact_game_core::Entity,_,add|{
            events.push((e,add));
            if events.len()==stop{Err(StepError::Invalid("stop"))}else{Ok(())}
        };
        let all=JointRead::All(vec![d,c]);
        assert_eq!(all.apply(&mut list,&mut emit).is_ok(),stop==0);
        assert_eq!(list,if stop==0{vec![d,c]}else{vec![a,b]});
        let n=if stop==0{4}else{stop};
        assert_eq!(events,&[(a.0,false),(b.0,false),(d.0,true),(c.0,true)][..n]);
        list=vec![a,b];
        events.clear();
        let changes=JointRead::Marked(vec![(0,None),(2,Some(d)),(4,Some(c)),(7,None)]);
        let result=changes.apply(&mut list,|e,_,add|{
            events.push((e,add));
            if events.len()==stop{Err(StepError::Invalid("stop"))}else{Ok(())}
        });
        assert_eq!(result.is_ok(),stop==0);
        assert_eq!(events,&[(d.0,true),(a.0,false),(c.0,true),(b.0,false)][..n]);
        assert_eq!(list,match stop{1=>vec![d,a,b],2=>vec![d,b],3=>vec![d,c,b],_=>vec![d,c]});
    }
}

// Save every ordered callback and each final list, including the prefix
// published when a callback refused the operation.
#[test]
fn joint_changes() {
    use std::io::Write;
    use exact_game_physics_core::{boundary::JointRead,EntityKey,Joint2D,StepError};
    let Some(path)=std::env::var_os("PC_JOINT_TRACE") else{return};
    let mut out=std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut seed=0x54023b76u32;
    let mut word=||{
        seed^=seed<<13;
        seed^=seed>>17;
        seed^=seed<<5;
        seed
    };
    let row=|index,generation| (EntityKey{index,generation}.to_entity(),
        Joint2D{endpoints:[EntityKey{index,generation};2],..Joint2D::default()});
    let count=std::env::var("PC_JOINT_N").unwrap().parse::<usize>().unwrap();
    for trial in 0..count {
        let mut list=(0..word()%12).map(|_|row(word()%12,word())).collect::<Vec<_>>();
        list.sort_by_key(|(e,_)|e.index);
        let key=|v:u32|if v%17==0{u32::MAX}else{v%16};
        let read=if trial%10==0 {
            JointRead::All((0..10).map(|i|row(i,word())).collect())
        }else{
            JointRead::Marked((0..10).map(|_|{
                let id=key(word());
                (id,if word()%4==0{None}else{Some(row(id,word()))})
            }).collect())
        };
        let stop=if trial%3==0{word()%12}else{u32::MAX};
        let mut issued=0;
        let result=read.apply(&mut list,|e,j,add|{
            assert_eq!(j.endpoints[0].to_entity(),e);
            out.write_all(&[u8::from(add)]).unwrap();
            out.write_all(&e.index.to_le_bytes()).unwrap();
            out.write_all(&e.generation.to_le_bytes()).unwrap();
            issued+=1;
            if issued==stop{Err(StepError::Invalid("stop"))}else{Ok(())}
        });
        out.write_all(&[2,u8::from(result.is_ok()),list.len() as u8]).unwrap();
        for (e,j) in list{
            assert_eq!(j.endpoints[0].to_entity(),e);
            out.write_all(&e.index.to_le_bytes()).unwrap();
            out.write_all(&e.generation.to_le_bytes()).unwrap();
        }
    }
    out.flush().unwrap();
}
