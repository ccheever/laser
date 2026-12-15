use laser_host_binding::ffi as k;

fn refusal(code: u32, publication: &str) -> Refusal {
    let mut buffer = vec![0; 128 + publication.len()];
    let n = k::gh_refusal(code, publication.as_bytes(), &mut buffer).unwrap();
    assert_ne!(n, 0);
    buffer.truncate(n as usize);
    Refusal(String::from_utf8(buffer).unwrap())
}
impl Origin {
    pub fn read(text: &str) -> (Self, &str) {
        let mark = k::gh_origin(text.as_bytes()).unwrap();
        let origin = [Self::Device, Self::Wake, Self::Tool, Self::App][mark.rank as usize];
        (origin, &text[mark.body as usize..])
    }
}
pub fn rgba_readback(format: Format, bytes: &mut [u8]) -> Result<(), Refusal> {
    k::gh_rgba_readback(format as u32, bytes)
        .unwrap()
        .then_some(())
        .ok_or_else(|| refusal(6, ""))
}
fn decode_placement(p: u32) -> Option<Placement> {
    (p != 0).then_some(Placement {
        offset: p as u8,
        clamped: p > 255,
    })
}
pub fn place(
    began: HostTime,
    hz: std::num::NonZeroU32,
    n: u8,
    stamp: HostTime,
) -> Option<Placement> {
    decode_placement(k::gh_place(began.0, hz.get(), n.into(), stamp.0).unwrap())
}
fn encode(v: ViewFacts) -> k::GhView {
    k::GhView {
        x: v.points[0],
        y: v.points[1],
        scale: v.scale,
        top: v.safe[0],
        right: v.safe[1],
        bottom: v.safe[2],
        left: v.safe[3],
    }
}
fn dimensions(p: k::GhPixels) -> Result<[u32; 2], Refusal> {
    (p.width != 0)
        .then_some([p.width, p.height])
        .ok_or_else(|| refusal(7, ""))
}
