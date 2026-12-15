fn check_geometry() {
    check_ribbon();
    check_organic();
    check_architecture();
    check_height();
    assert_eq!(k::g3_vertex_layout(2).unwrap(), 0x10401);
    let v = k::g3_vertex_new(0, 0, 0, 0, 0, 0).unwrap();
    assert_eq!(v.rgba, u32::MAX);
    assert_eq!(k::g3_vertex_colour(&v, 55).unwrap().rgba, 55);
    assert_eq!(k::g3_shape_empty().unwrap().vertex_count, 0);
    let one = 1f32.to_bits();
    let two = 2f32.to_bits();
    assert!(k::g3_shape_sizes(&[one, two]).unwrap());
    let mut v = [0; 196];
    let mut ix = [0; 96];
    assert_eq!(
        k::g3_shape_plan(0, one, one, two, 0, 0).unwrap().remaining,
        36
    );
    assert_eq!(
        k::g3_shape_cuboid(one, one, two, &mut v, &mut ix)
            .unwrap()
            .vertex_count,
        24
    );
    assert_eq!(k::g3_shape_bounds(&v[..168]).unwrap().high_z, two);
    let mut b = [0; 28];
    assert!(k::g3_shape_bytes(&v[..7], &mut b).unwrap());
    assert_eq!(&b[24..], &[255; 4]);
    assert_eq!(
        k::g3_shape_plane(one, two, &mut v, &mut ix)
            .unwrap()
            .index_count,
        6
    );
    assert_eq!(
        k::g3_shape_sphere(one, 4, &mut v, &mut ix)
            .unwrap()
            .vertex_count,
        15
    );
    assert_eq!(
        k::g3_shape_cylinder(one, two, 4, &mut v, &mut ix)
            .unwrap()
            .vertex_count,
        22
    );
    assert_eq!(
        k::g3_shape_capsule(one, two, 4, &mut v, &mut ix)
            .unwrap()
            .vertex_count,
        20
    );
    assert_eq!(
        k::g3_shape_cone(one, two, 4, &mut v, &mut ix)
            .unwrap()
            .vertex_count,
        18
    );
    assert_eq!(
        k::g3_shape_ring(one, two, 4, &mut v, &mut ix)
            .unwrap()
            .vertex_count,
        10
    );
    assert_eq!(
        k::g3_shape_torus(one, two, 4, 4, &mut v, &mut ix)
            .unwrap()
            .vertex_count,
        25
    );
}

fn check_height() {
    assert_eq!(k::g3_shape_height_limit().unwrap(), 1048576);
    let mut s = [0; 10];
    let one = 1f32.to_bits();
    assert_eq!(
        k::g3_shape_try_heightfield_bounds(0, 0, one, one, 0, 2, 0, false, &mut s)
            .unwrap()
            .tag,
        1
    );
    assert_eq!(
        k::g3_shape_heightfield(0, 1, one, one, &mut s).unwrap().tag,
        8
    );
    assert_eq!(
        k::g3_shape_heightfield(1, 1, one, one, &mut s).unwrap().tag,
        0
    );
    let mut h = [0; 4];
    for i in 0..4 {
        let q = k::g3_shape_height_next(&s).unwrap();
        assert_eq!((q.op, q.first), (1, i));
        assert_eq!(
            k::g3_shape_height_accept(i, one, &mut s, &mut h).unwrap(),
            0
        );
    }
    assert_eq!(h, [one; 4]);
    let mut v = [0; 28];
    let mut ix = [0; 6];
    assert_eq!(
        k::g3_shape_height_finish(&s, &h, &mut v, &mut ix)
            .unwrap()
            .index_count,
        6
    );
    assert_eq!(ix, [0, 2, 1, 1, 2, 3]);
}

fn check_architecture() {
    let x = 1f32.to_bits();
    let w = 0.25f32.to_bits();
    let mut v = [0; 2072];
    let mut ix = [0; 444];
    assert_eq!(
        k::g3_shape_arch_plan(0, x, x, x, w, 0).unwrap().completed,
        96
    );
    assert_eq!(
        k::g3_shape_beveled_cuboid(x, x, x, w, &mut v, &mut ix)
            .unwrap()
            .vertex_count,
        96
    );
    assert_eq!(
        k::g3_shape_wedge(x, x, x, &mut v, &mut ix)
            .unwrap()
            .vertex_count,
        18
    );
    assert_eq!(
        k::g3_shape_gable_roof(x, x, x, w, &mut v, &mut ix)
            .unwrap()
            .index_count,
        24
    );
    assert_eq!(
        k::g3_shape_arch(x, x, x, w, 4, &mut v, &mut ix)
            .unwrap()
            .vertex_count,
        104
    );
    let p = [0, 0, x, 0, 0, x];
    assert_eq!(
        k::g3_shape_profile_plan(false, x, &p).unwrap().completed,
        18
    );
    assert_eq!(
        k::g3_shape_extrude_polygon(&p, x, &mut [0; 3], &mut v, &mut ix)
            .unwrap()
            .index_count,
        24
    );
    assert_eq!(
        k::g3_shape_lathe(&p, 8, &mut v, &mut ix)
            .unwrap()
            .index_count,
        48
    );
}

fn check_organic() {
    let x = 1f32.to_bits();
    let mut v = [0; 2352];
    let mut ix = [0; 1920];
    assert_eq!(k::g3_shape_organic_plan(1, x, 0, 2).unwrap().completed, 162);
    assert_eq!(
        k::g3_shape_grass_tuft(4, x, x, &mut v, &mut ix)
            .unwrap()
            .vertex_count,
        40
    );
    assert_eq!(
        k::g3_shape_boulder(x, 2, 42, &mut v, &mut ix)
            .unwrap()
            .index_count,
        960
    );
    assert_eq!(
        k::g3_shape_canopy(x, x, 8, 37, &mut v, &mut ix)
            .unwrap()
            .vertex_count,
        336
    );
}
fn check_ribbon() {
    let x = 1f32.to_bits();
    let pts = [0, 0, 0, x, 0, 0];
    let plan = k::g3_shape_ribbon_plan(&pts, x, x).unwrap();
    assert_eq!((plan.detail, plan.completed, plan.remaining), (37, 24, 36));
    let mesh = k::g3_shape_ribbon(&pts, x, x, &mut [0; 37], &mut [0; 168], &mut [0; 36]).unwrap();
    assert_eq!((mesh.status, mesh.completed, mesh.remaining), (0, 24, 36));
}
