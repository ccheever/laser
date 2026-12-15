// Also used in a native probe. Inspect the slice before narrowing its
// address to the wasm32 export width.
use crate::k;
#[path = "../tests/lantern_frames/mod.rs"]
mod lantern;

fn packet(op: u32, body: Vec<u8>) -> &'static [u8] {
    let n = k::g2_packet_size(op, body.len().try_into().unwrap()).unwrap();
    assert_ne!(n, 0);
    let mut dst = vec![0; n as usize];
    assert!(k::g2_frame_packet(&body, &mut dst).unwrap());
    Box::leak(dst.into_boxed_slice())
}

fn lantern_request(entry: u32, value: u32) -> [u32; 3] {
    let mut r = [0; 3];
    assert!(k::g2_lantern(entry, value, &mut r).unwrap());
    r
}

fn lantern_packet() -> &'static [u8] {
    let [op, _, _] = lantern_request(0, 0);
    match op {
        1 => packet(op, lantern::encoded()),
        _ => unreachable!(),
    }
}
pub extern "C" fn lantern_frames() -> u32 {
    u32::try_from(lantern_packet().as_ptr() as usize).expect("packet address exceeds wasm32")
}
fn prepare(tick: u32) -> Box<lantern::Reading> {
    let [2, t, _] = lantern_request(1, tick) else {
        unreachable!()
    };
    Box::new(lantern::prepare(t.into()))
}
pub extern "C" fn lantern_prepare(tick: u32) -> *mut lantern::Reading {
    Box::into_raw(prepare(tick))
}
pub extern "C" fn lantern_measure(r: &mut lantern::Reading, repeats: u32) {
    let [3, n, _] = lantern_request(2, repeats) else {
        unreachable!()
    };
    lantern::measure(r, n);
}
pub extern "C" fn lantern_report(tick: u32) -> u64 {
    let [4, t, omit] = lantern_request(3, tick) else {
        unreachable!()
    };
    lantern::report_digest(t.into(), omit != 0)
}

fn compare(bytes: &[u8], expected: Vec<u8>) {
    assert_eq!(&bytes[..4], &(u32::try_from(expected.len()).expect("packet length exceeds u32")).to_le_bytes());
    assert_eq!(&bytes[4..], expected);
}

#[test]
fn lantern_page() {
    compare(lantern_packet(), lantern::encoded());
    let mut r = prepare(41);
    lantern_measure(&mut r, 1);
    assert_eq!(lantern_report(41), lantern::report_digest(41, false));
}

#[path = "../tests/layered/mod.rs"]
mod layered;
fn layer_packet(hostile: bool, bound: u32) -> &'static [u8] {
    let mut r = [0; 2];
    assert!(k::g2_layered(hostile, bound, &mut r).unwrap());
    let body = match r {
        [5, n] => layered::encoded(layered::frames(n)),
        [6, _] => layered::encoded(layered::hostile().into_iter().map(|h| h.0)),
        _ => unreachable!(),
    };
    packet(r[0], body)
}
pub extern "C" fn layered_frames(bound: u32) -> u32 {
    u32::try_from(layer_packet(false, bound).as_ptr() as usize).expect("packet address exceeds wasm32")
}
pub extern "C" fn layered_hostile() -> u32 {
    u32::try_from(layer_packet(true, 0).as_ptr() as usize).expect("packet address exceeds wasm32")
}
#[test]
fn layered_page() {
    compare(
        layer_packet(false, layered::BOUND),
        layered::encoded(layered::frames(layered::BOUND)),
    );
    compare(
        layer_packet(true, 0),
        layered::encoded(layered::hostile().into_iter().map(|h| h.0)),
    );
}

#[path = "../tests/particle_measure/mod.rs"]
mod particles;

fn particle_packet(slots: u32, repeats: u32) -> &'static [u8] {
    let mut r = [0; 3];
    assert!(k::g2_particle_page(false, slots, repeats, &mut r).unwrap());
    let [7, slots, repeats] = r else {
        unreachable!()
    };
    packet(r[0], particles::encoded(slots, repeats))
}
pub extern "C" fn particle_frames(slots: u32, repeats: u32) -> u32 {
    u32::try_from(particle_packet(slots, repeats).as_ptr() as usize).expect("packet address exceeds wasm32")
}
pub extern "C" fn particle_report_count() -> u32 {
    let mut r = [0; 3];
    assert!(k::g2_particle_page(true, 0, 0, &mut r).unwrap());
    let [8, count, at] = r else { unreachable!() };
    let (renderer, sim, view) = particles::prepared(count);
    u32::try_from(renderer.report(&sim, &view, f32::from_bits(at)).seen.len()).expect("seen count exceeds u32")
}
#[test]
fn particle_page() {
    compare(particle_packet(24, 2), particles::encoded(24, 2));
    let (renderer, sim, view) = particles::prepared(24);
    assert_eq!(
        particle_report_count(),
        u32::try_from(renderer.report(&sim, &view, 0.5).seen.len()).expect("seen count exceeds u32")
    );
}
