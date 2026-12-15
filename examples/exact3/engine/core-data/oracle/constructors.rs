#[test]
fn cd_trace_const_viewport() {
    const P: Sample=Sample::from_points([12.,-0.]);
    const MAKE: fn(&LayoutEnv)->Sample=Sample::from_env;
    let env=LayoutEnv::default();
    let mut v=[0;34];
    assert!(crate::k::cd_viewport_from_points(12f32.to_bits(),(-0f32).to_bits(),&mut v).unwrap());
    assert_eq!(v,P.pack());
    let sample=MAKE(&env);
    let mut input=sample.pack();
    input[7]=42;
    input[11]=1;
    assert!(crate::k::cd_viewport_from_env(&input,&mut v).unwrap());
    assert_eq!(v,sample.pack());
}
