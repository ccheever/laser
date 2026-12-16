mod payload {
    include!("abi/gm_pacing_store.rs");
}
mod ranges {
    include!("abi/gm_pacing.rs");
}
fn payloads(limit: usize) -> usize {
    let mut rng=0xb65a9d67eadcaf01_u64;
    let mut next=|| {
        rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        rng
    };
    let float=[0_u32,1<<31,1,0x7f800000,0xff800000,0x7fc0a123,0x3f800000,0x40000000];
    let times=[0_u64,1<<63,1,0x7ff0000000000000,0xfff0000000000000,0x7ff8123400000001];
    let shared=Shared::default();
    let mut cell=payload::GmPacingCell::default();
    let mut count=0;
    for i in 0..limit {
        let bits=if i<16 {float[i/2]} else {next() as u32};
        let present=i%2==0;
        let rate=f32::from_bits(bits);
        let reference=frame_rate(present.then_some(rate));
        let mut range=[1;3];
        assert_eq!(ranges::gm_pacing_rate(present,bits,&mut range).unwrap(),3);
        assert_eq!(range,[reference.minimum,reference.maximum,reference.preferred].map(f32::to_bits),"rate {bits:#x}");
        let valid=validate_latency(rate);
        assert_eq!(ranges::gm_pacing_latency(bits).unwrap(),valid.is_ok(),"latency {bits:#x}");
        if let Ok(x)=valid { assert_eq!(x.to_bits(),bits); }
        let mut words=|| if i<times.len() {times[i]} else {next()};
        let mut loan=payload::GmUpdate {
            serial: words(), arrived_bits: words(), target_bits: words(),
            presentation_bits: words(), drawable_id: words() as usize as u64,
        };
        let mut input=loan;
        let update=DisplayUpdate {
            serial: loan.serial, arrived: f64::from_bits(loan.arrived_bits),
            target: f64::from_bits(loan.target_bits),
            target_presentation: f64::from_bits(loan.presentation_bits),
            drawable_id: loan.drawable_id as usize,
        };
        let drawable=present.then_some(ffi::SendDrawable(None));
        assert!(!shared.deliver(drawable,update,0));
        let actual=shared.slot().pending.take().unwrap();
        input.serial=actual.update.serial;
        assert_eq!(payload::gm_pacing_exchange(&mut cell,&mut loan,2,input.serial,present).unwrap(),0);
        assert_eq!(payload::gm_pacing_exchange(&mut cell,&mut loan,0,0,false).unwrap(),
                   if actual.drawable.is_some() {2} else {1});
        assert_eq!(loan,input,"pending update {i}");
        assert_eq!(loan.arrived_bits,actual.update.arrived.to_bits());
        assert_eq!(loan.target_bits,actual.update.target.to_bits());
        assert_eq!(loan.presentation_bits,actual.update.target_presentation.to_bits());
        assert_eq!(loan.drawable_id,actual.update.drawable_id as u64);
        count+=1;
    }
    count
}
