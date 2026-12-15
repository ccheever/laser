fn check_visibility() {
    let cell = 16f32.to_bits();
    assert_eq!(k::g3_cull(false).unwrap().detail, cell);
    assert_eq!(k::g3_cull_cell(false, cell).unwrap().detail, cell);
    let mut order = k::g3_culling_install(cell, true, 0, 0).unwrap();
    assert_eq!(order.cell, cell);
    assert!(k::g3_culling_models(order).unwrap());
    assert_eq!(k::g3_culling_register(order, 0, 2).unwrap().target, cell);
    let mut table = [0; 2];
    order = k::g3_culling_accept(order, 0, 5, &mut table).unwrap();
    assert_eq!(order.bound_count, 1);
    assert_eq!(k::g3_culling_put(order, &table, 0, 0, 3).unwrap().target, 5);
    assert!(k::g3_shape_order_put(false, 0, 0, 0, 0, 0, 0).unwrap());
    assert_eq!(
        k::g3_culling_commit(true, 7, 3, false, 0, 0, 0, 0, 0)
            .unwrap()
            .offset,
        7
    );
    assert_eq!(k::g3_panes_declare(true, 8, 4).unwrap().first, 11);
    assert_eq!(k::g3_panes_text(b"  ab ", false, &mut [0; 8]).unwrap(), 3);
    assert_eq!(k::g3_panes_name(1, &mut [0; 16]).unwrap(), 15);
}
