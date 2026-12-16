#[no_mangle]
pub extern "C" fn particle_frames(slots:u32,repeats:u32)->u32 {
    let mut r=[0;3];
    assert!(k::g2_particle_page(false,slots,repeats,&mut r).unwrap());
    let [7,n,t]=r else {unreachable!()};
    packet(r[0],reading::encoded(n,t))
}
#[cfg(exact_particles_report)]
#[no_mangle]
pub extern "C" fn particle_report_count()->u32 {
    let mut r=[0;3];
    assert!(k::g2_particle_page(true,0,0,&mut r).unwrap());
    let [8,n,at]=r else {unreachable!()};
    let (renderer,sim,view)=reading::prepared(n);
    u32::try_from(renderer.report(&sim,&view,f32::from_bits(at)).seen.len()).unwrap()
}
#[test]
fn particle_page() {
    compare(particle_frames(24,2),reading::encoded(24,2));
    #[cfg(exact_particles_report)] {
        let (renderer,sim,view)=reading::prepared(24);
        assert_eq!(particle_report_count(),u32::try_from(renderer.report(&sim,&view,0.5).seen.len()).unwrap());
    }
}

#[cfg(exact_particles_arrival)]
#[test]
fn stationary_arrivals() {
    let expected = arrivals::reference_packet();
    let handle = arrivals::particle_arrivals();
    assert_eq!(handle, 1);
    assert_eq!(OUTPUT.take().unwrap(), expected);
}
