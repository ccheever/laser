use crate::{abi::ffi, driver::*};
#[cfg(test)]
use crate::pack::*;
#[cfg(test)]
use exact_game_core::Lens;
use exact_game_core::data::refusal::{raise_refusal, Argument, Refusal};

#[cfg(test)]
fn frame_lens(l: Lens) -> ! {
    let mut a = [0; 50];
    a[..5].copy_from_slice(&lens(l));
    raise(374, &[0; 200], &a)
}
pub fn raise(status: u32, s: &Words, a: &Args) -> ! {
    let mut fields = [0; 7];
    assert_eq!(
        ffi::cam_refusal(status, s[0], a[49], a, s, &mut fields).unwrap(),
        0
    );
    deliver(fields, a)
}
// K renders every byte of the text and chooses the delivery arguments.
// The host converts them to the core Refusal type and raises it. Core's
// Refusal holds &'static str, so a delivered text is leaked once per refusal.
fn text(fields: &[u32; 7], part: u32) -> String {
    let mut buf = [0u8; 512];
    let n = ffi::cam_message(fields, part, &mut buf).unwrap();
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}
fn leak(fields: &[u32; 7], part: u32) -> &'static str {
    Box::leak(text(fields, part).into_boxed_str())
}
fn arguments(fields: &[u32; 7], words: &[u32], count: usize) -> Vec<Argument> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < count {
        let [kind, lo, hi] = [words[3 * i], words[3 * i + 1], words[3 * i + 2]];
        i += 1;
        out.push(match kind {
            1 => Argument::Text(leak(fields, 1)),
            2 => Argument::Float(lo),
            3 => Argument::Unsigned(u64::from(lo) | (u64::from(hi) << 32)),
            4 => {
                let nested = arguments(fields, &words[3 * i..], lo as usize);
                i += lo as usize;
                Argument::Nested(Box::new(Refusal {
                    code: leak(fields, 3),
                    arguments: nested,
                }))
            }
            _ => unreachable!("camera argument kind {kind}"),
        });
    }
    out
}
pub fn deliver(fields: [u32; 7], _a: &Args) -> ! {
    let mut words = [0; 18];
    let count = ffi::cam_arguments(&fields, &mut words).unwrap();
    if count != u32::MAX
        && cfg!(any(
            exact_delivery_refusals,
            exact_camera_delivery_refusals,
            all(target_arch = "wasm32", not(debug_assertions))
        ))
    {
        raise_refusal(Refusal {
            code: leak(&fields, 2),
            arguments: arguments(&fields, &words, count as usize),
        })
    }
    // A template without arguments panics with a static string, as panic! does.
    if count == 0 {
        std::panic::panic_any(leak(&fields, 0))
    }
    panic!("{}", text(&fields, 0))
}
