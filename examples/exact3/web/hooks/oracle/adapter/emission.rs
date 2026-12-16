extern crate hook_ffi;
use self::hook_ffi::ffi as k;
use std::borrow::Cow;
pub(crate) const AUDIT: bool = option_env!("EXACT_CONTROL_AUDIT").is_some();

// -1 requests another destination. Exhaustion must not wrap through
// usize or ask the binding for a slice one byte past its largest length.
fn growth(len: usize) -> Option<usize> {
    let next = len.saturating_mul(2).min(u32::MAX as usize);
    (next > len).then_some(next)
}

pub(crate) fn write(
    mut call: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>,
) -> Result<String, i64> {
    let mut draft = vec![0; 256];
    loop {
        let status = call(&mut draft).unwrap();
        if status == -1 {
            let next = growth(draft.len()).ok_or(-1i64)?;
            draft
                .try_reserve_exact(next - draft.len())
                .map_err(|_| -1i64)?;
            draft.resize(next, 0);
            continue;
        }
        if status < 0 {
            return Err(status);
        }
        assert!(status as usize <= draft.len());
        draft.truncate(status as usize);
        return Ok(String::from_utf8(draft).unwrap());
    }
}

// The legacy view contains &'static str fields. Resolve only strings
// already in the finite pool and keep no per-call allocation.
pub(crate) fn intern(s: String) -> &'static str {
    INTERN
        .iter()
        .copied()
        .find(|&v| v == s)
        .expect("unrecognized static hook")
}
pub(crate) fn literal(tag: u32, opt: bool) -> &'static str {
    intern(write(|d| k::web_hooks_literal(tag, opt, d)).unwrap())
}
pub(crate) fn owned(template: &str) -> Cow<'_, str> {
    let rendered = transfer::owned(template, AUDIT);
    if AUDIT {
        Cow::Owned(rendered)
    } else {
        assert_eq!(rendered, template);
        Cow::Borrowed(template)
    }
}
pub(crate) fn routed_payload(index: u32, body: &str) -> String {
    if body.len() > transfer::WINDOW {
        let layout = write(|d| k::web_hooks_payload(index, b"\x01", AUDIT, d)).unwrap();
        return transfer::expand(&layout, body, "");
    }
    write(|d| k::web_hooks_payload(index, body.as_bytes(), AUDIT, d)).unwrap()
}
impl RowHooks {
    pub(crate) fn placement(&self) -> &'static str {
        literal(5 * u32::from(self.stable_focus), false)
    }
    pub(crate) fn drop_child(&self) -> &'static str {
        literal(6, self.control_drop)
    }
    pub(crate) fn remove(&self) -> String {
        if self.retire.len() > transfer::WINDOW {
            let layout = write(|d| k::web_hooks_remove(b"\x01", d)).unwrap();
            return transfer::expand(&layout, &self.retire, "");
        }
        write(|d| k::web_hooks_remove(self.retire.as_bytes(), d)).unwrap()
    }
    pub(crate) fn runtime(&self, input: &str, click: &str, inert: &str) -> Result<String, String> {
        let flags = [
            self.stable_focus,
            self.row_input,
            self.native_views,
            self.window_items,
            self.window_rows,
        ]
        .into_iter()
        .rev()
        .fold(0, |m, b| m << 1 | u32::from(b));
        write(|d| {
            k::web_hooks_runtime(
                flags,
                self.press.as_bytes(),
                input.as_bytes(),
                self.mount.as_bytes(),
                self.attrs.as_bytes(),
                self.record.as_bytes(),
                inert.as_bytes(),
                click.as_bytes(),
                self.retire.as_bytes(),
                self.after_patch.as_bytes(),
                d,
            )
        })
        .map_err(|code| {
            error(
                code,
                &[
                    "press",
                    "input",
                    "mount",
                    "attrs",
                    "record",
                    "native-view",
                    "window-children",
                    "inert",
                    "click",
                    "focus",
                    "placement",
                    "selection",
                    "remove",
                    "after-patch",
                ],
            )
        })
    }
}
fn error(code: i64, names: &[&str]) -> String {
    let name = names[usize::try_from(-4 - code).unwrap()];
    write(|d| k::web_hooks_error(name.as_bytes(), d)).unwrap()
}
pub(crate) fn parts(template: &str, values: &[(&str, &str)]) -> Result<String, String> {
    let mut pairs = Vec::new();
    for (key, value) in values {
        pairs.extend(u32::try_from(key.len()).unwrap().to_le_bytes());
        pairs.extend(u32::try_from(value.len()).unwrap().to_le_bytes());
        pairs.extend(key.as_bytes());
        pairs.extend(value.as_bytes());
    }
    write(|d| k::web_hooks_parts(template.as_bytes(), &pairs, d))
        .map_err(|code| error(code, &values.iter().map(|v| v.0).collect::<Vec<_>>()))
}
