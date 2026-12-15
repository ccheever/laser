#[test]
fn aw_capture_ffi() {
    use crate::aw_bytes;
    for usage in (0..=255).chain([0xffff,0xdead,u32::MAX]) {
        let name=hid_usage_to_w3c_code(usage).unwrap_or("");
        println!("AW aw_hid_case(usage: {usage}, expected: {})",aw_bytes(name.as_bytes()));
    }
    for code in [0,1,2,3,4,255] {
        let n=match pressure_level(code) {
            Some(Level::Nominal)=>0, Some(Level::Fair)=>1, Some(Level::Serious)=>2,
            Some(Level::Critical)=>3, None=>4,
        };
        println!("AW aw_pressure({code})=={n}");
    }
    for (w,h,scale) in [(20000,20000,2.),(8193,10,1.),(0,0,3.),(390,844,f32::NAN),(1170,2532,3.),(8192,1,1.),(8191,2,-1.),(320,240,0.),(32,64,f32::INFINITY),(u32::MAX,0,f32::from_bits(1))] {
        let facts=crate::view_facts([w,h],scale);
        let [x,y]=layer_facts(w,h,scale).map_or([0,0],|p|p.0);
        println!("AW aw_view_case(w: {w}, h: {h}, scale: {}, x: {}, y: {}, norm: {}, px: {x}, py: {y})",scale.to_bits(),facts.points[0].to_bits(),facts.points[1].to_bits(),facts.scale.to_bits());
    }
    for x in [47.,0.,34.,-0.,-2.,f32::NAN,f32::INFINITY,f32::MAX,f32::from_bits(1)] {
        let y=crate::sanitize_safe_area([x;4])[0];
        println!("AW f32_to_bits(aw_safe(f32_from_bits({})))=={}",x.to_bits(),y.to_bits());
    }
    for cap in [0,1,2,3,4,5,6,7,8,9,10,100] {
        let text="aé🍀z";
        let h=ExactWorldHandle::ended(text,Arc::new(WakeCallback{context:0,signal:None,release:None}));
        let mut buf=[0u8;100];
        let n=unsafe {exact_world_take_refusal(h,buf.as_mut_ptr(),cap)};
        unsafe {exact_world_close(h)};
        assert_eq!(&buf[..n],&text.as_bytes()[..n]);
        println!("AW aw_prefix(text: {}, capacity: {cap})=={n}",aw_bytes(text.as_bytes()));
    }
}
