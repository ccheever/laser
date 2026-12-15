fn check_geometry() {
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
