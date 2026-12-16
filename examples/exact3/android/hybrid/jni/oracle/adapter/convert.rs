use crate::ah_k as k;
use exact_engine_api::WindowIntent;

pub(crate) fn select(op: u32, a: u64, b: u64) -> u64 {
    let op = if op == 4 && cfg!(target_arch = "aarch64") {
        8
    } else {
        op
    };
    k::ah_jni_select(op, a, b).unwrap()
}

// Bound temporary storage per call and never split a scalar.
fn chunks(mut s: &str, mut send: impl FnMut(&[u8])) {
    loop {
        let window = &s.as_bytes()[..s.len().min(65537)];
        let n = k::ah_jni_prefix(false, window, 65536).unwrap() as usize;
        assert!(n > 0 || s.is_empty());
        send(&s.as_bytes()[..n]);
        if n == s.len() {
            return;
        }
        s = &s[n..];
    }
}
pub(crate) fn units(s: &str) -> Vec<u16> {
    let mut out = Vec::new();
    chunks(s, |bytes| {
        let base = out.len();
        out.resize(base + bytes.len(), 0u16);
        // The initialized, aligned loan is exclusively borrowed until the ABI returns.
        let buf = unsafe {
            std::slice::from_raw_parts_mut(out[base..].as_mut_ptr().cast::<u8>(), bytes.len() * 2)
        };
        let n = k::ah_jni_string(1, bytes, buf).unwrap();
        out.truncate(base + usize::try_from(n).unwrap() / 2);
        #[cfg(target_endian = "big")]
        for unit in &mut out[base..] {
            *unit = u16::from_le(*unit);
        }
    });
    out
}
pub(crate) fn safe(message: &str) -> String {
    let mut out = Vec::new();
    chunks(message, |bytes| {
        let mut buf = vec![0; bytes.len()];
        let n = k::ah_jni_string(2, bytes, &mut buf).unwrap();
        out.extend_from_slice(&buf[..n as usize]);
    });
    String::from_utf8(out).unwrap()
}
pub(crate) fn decimal(n: u64) -> String {
    let mut buf = [0; 20];
    let len = k::ah_jni_decimal(n, &mut buf).unwrap();
    String::from_utf8(buf[..len as usize].to_vec()).unwrap()
}
pub(crate) fn frame(aborted: Vec<u64>) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + 8 * aborted.len());
    for (i, ids) in aborted.chunks(8192).enumerate() {
        let start = out.len();
        out.resize(start + 4 + ids.len() * 8, 0);
        let len = k::ah_jni_aborted(ids, aborted.len() as u64, i == 0, &mut out[start..]).unwrap();
        out.truncate(start + len as usize);
    }
    out
}
pub(crate) fn intents(intents: Vec<WindowIntent>) -> Vec<String> {
    let mut flat = Vec::with_capacity(intents.len() * 4);
    for intent in intents {
        let (open, flag, url, target) = match intent {
            WindowIntent::Open {
                url,
                target_id,
                reuse,
                ..
            } => (true, reuse, Some(url), target_id),
            WindowIntent::Close { force, .. } => (false, force, None, None),
        };
        let mut buf = [0; 8];
        let len = k::ah_jni_window_intent(open, flag, target.is_some(), &mut buf).unwrap();
        flat.push(String::from_utf8(buf[..len as usize].to_vec()).unwrap());
        let mut fields = [None, url, target];
        for &idx in &buf[6..8] {
            flat.push(fields[idx as usize].take().unwrap_or_default());
        }
        flat.push(String::from_utf8(vec![buf[5]]).unwrap());
    }
    flat
}

pub(crate) fn decode(units: &[u16]) -> Option<String> {
    #[cfg(target_endian = "big")]
    let storage = units.iter().map(|u| u.to_le()).collect::<Vec<_>>();
    #[cfg(target_endian = "big")]
    let units = storage.as_slice();
    // View only the initialized code units supplied by GetStringRegion.
    let mut raw = unsafe {
        std::slice::from_raw_parts(units.as_ptr().cast::<u8>(), std::mem::size_of_val(units))
    };
    let mut out = Vec::new();
    while !raw.is_empty() {
        let window = &raw[..raw.len().min(131074)];
        let n = k::ah_jni_prefix(true, window, 131072).unwrap() as usize;
        assert!(n > 0);
        let base = out.len();
        out.resize(base + 3 * (n / 2), 0);
        let used = k::ah_fields_decode_utf16_strict(&raw[..n], &mut out[base..]).unwrap();
        out.truncate(base + usize::try_from(used).ok()?);
        raw = &raw[n..];
    }
    String::from_utf8(out).ok()
}
use exact_motion::gesture::{GestureCommit, GestureCommitKind};

pub(crate) fn append_fields(
    flat: &mut Vec<String>,
    action: bool,
    node: u64,
    wire: u64,
    text: String,
) {
    let mut fields = [0; 6];
    let n = k::ah_jni_columns(action, node, wire, &mut fields).unwrap();
    let mut text = Some(text);
    for entry in fields[..n as usize * 2].chunks_exact(2) {
        flat.push(match entry[0] {
            0 => decimal(entry[1]),
            1 => text.take().unwrap(),
            _ => unreachable!(),
        });
    }
}
pub(crate) fn commit(flat: &mut Vec<String>, c: GestureCommit) {
    use GestureCommitKind::*;
    let mut data = [""; 4];
    let mut present = false;
    let (tag, values) = match &c.kind {
        SwipeRight => (0, [0.; 6]),
        SwipeLeft => (1, [0.; 6]),
        DetentRelease { target, velocity } => (2, [*target, *velocity, 0., 0., 0., 0.]),
        HeightRelease { height, velocity } => (3, [*height, *velocity, 0., 0., 0., 0.]),
        TransformRelease {
            x,
            y,
            scale,
            vx,
            vy,
            vscale,
        } => (4, [*x, *y, *scale, *vx, *vy, *vscale]),
        DoubleTap => (5, [0.; 6]),
        LongPress => (6, [0.; 6]),
        PanRelease { vx, vy } => (7, [*vx, *vy, 0., 0., 0., 0.]),
        ReorderDrop(drop) => {
            data = [
                &drop.item_key,
                drop.before_key.as_deref().unwrap_or_default(),
                &drop.from_list_id,
                &drop.to_list_id,
            ];
            present = drop.before_key.is_some();
            (8, [0.; 6])
        }
    };
    let wire = k::motion_gesture_commit_wire_id(tag).unwrap();
    let [item, before, from, to] = data.map(str::as_bytes);
    let mut buf = vec![0; 96];
    loop {
        let reply = k::motion_gesture_commit_format_payload(
            tag, &values, item, before, from, to, present, &mut buf,
        )
        .unwrap();
        if reply.status == 1 {
            buf.resize(usize::try_from(reply.needed).unwrap(), 0);
            continue;
        }
        assert_eq!(reply.status, 0);
        buf.truncate(reply.end as usize);
        append_fields(
            flat,
            false,
            c.node,
            wire as u64,
            String::from_utf8(buf).unwrap(),
        );
        return;
    }
}
pub(crate) fn plan(app: bool, refusal: &str) -> String {
    let mut bytes = Vec::new();
    chunks(refusal, |fragment| {
        let start = bytes.len();
        bytes.resize(start + fragment.len() + 32, 0);
        let size = k::ah_jni_plan(app, start == 0, fragment, &mut bytes[start..]).unwrap();
        bytes.truncate(start + size as usize);
    });
    String::from_utf8(bytes).unwrap()
}
pub(crate) fn notice(tag: u32, label: &str, n: usize, got: i32) -> String {
    // The sole label is the static palette name. Two 64-bit decimal
    // fields and all diagnostic literals fit in the remaining 96 bytes.
    let mut bytes = vec![0; label.len() + 96];
    let size = k::ah_jni_notice(tag, label.as_bytes(), n as u64, got, &mut bytes).unwrap();
    assert!(size as usize <= bytes.len());
    bytes.truncate(size as usize);
    String::from_utf8(bytes).unwrap()
}

pub(crate) fn schedule(token: u64, at_ms: f64, delay_ms: f64) -> (i64, [f64; 2]) {
    let mut words = [0; 2];
    let token = k::ah_jni_schedule(token, at_ms.to_bits(), delay_ms.to_bits(), &mut words).unwrap();
    (token as i64, words.map(f64::from_bits))
}
