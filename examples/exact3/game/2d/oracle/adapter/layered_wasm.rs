fn layer_packet(hostile:bool, bound:u32)->u32 {
    let mut r=[0;2];
    assert!(k::g2_layered(hostile,bound,&mut r).unwrap());
    let body=match r {
        [5,n]=>layered::encoded(layered::frames(n)),
        [6,_]=>layered::encoded(layered::hostile().into_iter().map(|h|h.0)),
        _=>unreachable!(),
    };
    packet(r[0],body)
}
#[no_mangle]
pub extern "C" fn layered_frames(bound:u32)->u32 {layer_packet(false,bound)}
#[no_mangle]
pub extern "C" fn layered_hostile()->u32 {layer_packet(true,0)}
#[test]
fn layered_page() {
    compare(layered_frames(layered::BOUND),layered::encoded(layered::frames(layered::BOUND)));
    compare(layered_hostile(),layered::encoded(layered::hostile().into_iter().map(|h|h.0)));
}
