use exact_game_core::data::refusal::Fragment;
use std::sync::OnceLock;

fn formats(write: &mut impl fmt::Write, values: impl ExactSizeIterator<Item = u8>) -> fmt::Result {
    let count = values.len();
    let mut emit = |request| {
        let mut buf = [0; 12];
        let n = crate::rc_native::rc_layout(request, &mut buf).unwrap() as usize;
        write.write_str(std::str::from_utf8(&buf[..n]).unwrap())
    };
    if count == 0 {
        return emit(5 << 8);
    }
    for (i, tag) in values.enumerate() {
        let mode = 1 + u32::from(i == 0) + 2 * u32::from(i + 1 == count);
        emit((mode << 8) | u32::from(tag))?;
    }
    Ok(())
}

impl fmt::Display for VertexFormats<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        formats(f, self.0.iter().map(|v| *v as u8))
    }
}
impl From<VertexFormats<'_>> for Argument {
    fn from(v: VertexFormats<'_>) -> Self {
        Self::Formats(
            v.0.iter()
                .map(|f| {
                    let mut byte = [0];
                    assert_eq!(
                        crate::rc_native::rc_layout((6 << 8) | (*f as u32), &mut byte).unwrap(),
                        1
                    );
                    byte[0]
                })
                .collect(),
        )
    }
}

fn static_name(sampled: bool, tag: u32) -> &'static str {
    static NAMES: [OnceLock<String>; 4] = [const { OnceLock::new() }; 4];
    NAMES[(sampled as usize) * 2 + tag as usize].get_or_init(|| {
        let mut buf = [0; 9];
        let n = crate::rc_native::rc_refusal_name(sampled, tag, &mut buf).unwrap() as usize;
        String::from_utf8(buf[..n].to_vec()).unwrap()
    })
}
pub(crate) fn role_name(role: crate::Role) -> &'static str {
    static_name(false, role as u32)
}
pub(crate) fn sampled_name(kind: crate::Sampled) -> &'static str {
    static_name(true, kind as u32)
}

const DELIVERY: bool = cfg!(any(
    exact_delivery_refusals,
    exact_render_delivery_refusals,
    all(target_arch = "wasm32", not(debug_assertions))
));

// K returns the code and a sequence of literal runs and borrowed arguments.
// Keep a static reference per declaration to match the data crate's ABI.
fn resolve(
    id: u32,
    slot: &'static OnceLock<[u8; 5]>,
    args: &[Argument],
    delivery: bool,
) -> (&'static str, String) {
    let mut tags = [0; 7];
    let mut words = [0; 7];
    for (i, arg) in args.iter().enumerate() {
        (tags[i], words[i]) = match arg {
            Argument::Unsigned(x) => (1, *x),
            Argument::Float(x) => (2, u64::from(*x)),
            Argument::Text(_) => (3, 0),
            Argument::Signed(x) => (4, *x as u64),
            Argument::Formats(_) => (6, 0),
            _ => unreachable!(),
        };
    }
    let mut buf = [0; 512];
    let n = crate::rc_native::rc_refusal(
        id,
        &tags[..args.len()],
        &words[..args.len()],
        delivery,
        &mut buf,
    )
    .unwrap() as usize;
    assert!(n >= 5);
    let code = slot.get_or_init(|| buf[..5].try_into().unwrap());
    assert_eq!(code, &buf[..5]);
    let mut text = String::new();
    let mut start = 5;
    for i in 5..n {
        if buf[i] >= 32 {
            continue;
        }
        text.push_str(std::str::from_utf8(&buf[start..i]).unwrap());
        match &args[usize::from(buf[i]) - 1] {
            Argument::Text(s) => text.push_str(s),
            Argument::Formats(xs) => formats(&mut text, xs.iter().copied()).unwrap(),
            _ => unreachable!(),
        }
        start = i + 1;
    }
    text.push_str(std::str::from_utf8(&buf[start..n]).unwrap());
    (std::str::from_utf8(code).unwrap(), text)
}
fn raise(id: u32, slot: &'static OnceLock<[u8; 5]>, arguments: Vec<Argument>) -> ! {
    let (code, text) = resolve(id, slot, &arguments, DELIVERY);
    if DELIVERY {
        raise_refusal(Refusal { code, arguments })
    }
    panic!("{text}")
}

fn fragment(id: u32, slot: &'static OnceLock<[u8; 5]>, arguments: Vec<Argument>) -> Fragment {
    let (code, _text) = resolve(
        id,
        slot,
        &arguments,
        cfg!(all(target_arch = "wasm32", not(debug_assertions))),
    );
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    return Fragment::new(_text, code, arguments);
    #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
    Fragment::delivery(code, arguments)
}

pub(crate) fn raise_pixel_fit(refusal: Fragment) -> ! {
    #[cfg(not(any(
        exact_delivery_refusals,
        exact_render_delivery_refusals,
        all(target_arch = "wasm32", not(debug_assertions))
    )))]
    panic!("{refusal}");
    #[cfg(any(
        exact_delivery_refusals,
        exact_render_delivery_refusals,
        all(target_arch = "wasm32", not(debug_assertions))
    ))]
    raise_refusal(refusal.data)
}
