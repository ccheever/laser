let mut state=1771u32;
for initial in [i32::MIN,-1,0,1,i32::MAX] {
    let mut p=Prepared::prepare(&Items::plain("aa bb"), &[TextStyle::default()],
        Settings::default(), &mut DeterministicShaper::default(), None).unwrap();
    p.settings.width=LayoutUnit::from_raw(initial);
    for _ in 0..32 {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        let filter=[BreakFilter::Layout,BreakFilter::MaxContent,BreakFilter::MinContent][(state%3) as usize];
        let before=p.offer();
        p.set_filter(filter);
        let after=p.offer();
        emit(&[0,before.width.raw() as u32,filter as u32,after.width.raw() as u32]);
    }
}
for byte in [0,1,0xfffffffe,0xffffffff,0x100000000,usize::MAX] {
    let result=std::panic::catch_unwind(||BreakPoint::new(byte,BreakKind::Soft).byte()).unwrap_or(0x100000000);
    emit(&[1,byte as u32,(byte>>32) as u32,result as u32,(result>>32) as u32]);
}
