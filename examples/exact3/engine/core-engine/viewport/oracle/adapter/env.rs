pub(super) fn to_core_env(sample:&ViewportSample)->exact_core::layout_seam::LayoutEnv {
    let mut dst=[0;56];
    assert!(k::ce_viewport_to_core_env(&transport::pack(*sample),&mut dst).unwrap());
    let mut env=unpack_env(&transport::unpack(&dst));
    env.keyboard_gap=f32::from_bits(dst[55]);
    env
}
pub(super) fn from_core_env(env:&exact_core::layout_seam::LayoutEnv,font:f32)->ViewportSample {
    let mut dst=[0;55];
    assert!(k::ce_viewport_from_core_env(&transport::pack(pack_env(env,0.)),font.to_bits(),&mut dst).unwrap());
    transport::unpack(&dst)
}
pub(super) fn from_core_fold(f:exact_core::layout_seam::ViewportFold)->exact_engine_api::ViewportFold {
    let src=transport::pack(ViewportSample{fold:pack_fold(f),..Default::default()});
    let mut dst=[0;25];
    assert!(k::ce_viewport_fold(&src,&mut dst).unwrap());
    let mut w=[0;55];
    w[..3].copy_from_slice(&dst[..3]);
    w[5]=dst[3];
    w[35..39].copy_from_slice(&dst[4..8]);
    w[3]=dst[8];
    w[39..].copy_from_slice(&dst[9..]);
    transport::unpack(&w).fold
}
