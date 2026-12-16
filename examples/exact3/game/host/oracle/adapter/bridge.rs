use laser_host_binding::ffi as k;

// Keep borrowed spans inside the u32 ABI and split str only at UTF-8
// boundaries. This size is also a whole number of RGBA pixels.
const SPAN: usize = 1 << 20;
fn first_span(text: &str) -> &str {
    &text[..text.floor_char_boundary(SPAN)]
}

fn refusal(code: u32, publication: &str) -> Refusal {
    // A name can exceed a single ABI slice. K formats a full first
    // span and the suffix. Insert any remaining UTF-8 bytes between them.
    let part = first_span(publication);
    let mut buffer = vec![0; 128 + part.len()];
    let n = k::gh_refusal(code, part.as_bytes(), &mut buffer).unwrap();
    assert_ne!(n, 0);
    buffer.truncate(n as usize);
    let mut reason = String::from_utf8(buffer).unwrap();
    if part.len() < publication.len() && reason.starts_with(part) {
        reason.insert_str(part.len(), &publication[part.len()..]);
    }
    Refusal(reason)
}

impl Origin {
    pub fn read(text: &str) -> (Self, &str) {
        let mut rest = text;
        let mut first = true;
        loop {
            let part = first_span(rest);
            let last = part.len() == rest.len();
            let mark = if first && last {
                k::gh_origin(part.as_bytes())
            } else {
                k::gh_origin_part(part.as_bytes(), first, last)
            }
            .unwrap();
            match mark.rank {
                3 => return (Self::App, text),
                5 => {
                    rest = &rest[part.len()..];
                    first = false;
                }
                rank => {
                    let origin = [Self::Device, Self::Wake, Self::Tool][rank as usize];
                    return (origin, &rest[mark.body as usize..]);
                }
            }
        }
    }
}
pub fn rgba_readback(format: Format, bytes: &mut [u8]) -> Result<(), Refusal> {
    // Check the possibly incomplete tail before modifying any whole span.
    let (whole, tail) = bytes.split_at_mut(bytes.len() / SPAN * SPAN);
    for pixels in std::iter::once(tail).chain(whole.chunks_mut(SPAN)) {
        if !k::gh_rgba_readback(format as u32, pixels).unwrap() {
            return Err(refusal(6, ""));
        }
    }
    Ok(())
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
