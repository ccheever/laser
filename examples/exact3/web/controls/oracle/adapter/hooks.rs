use crate::control_ffi::ffi as k;

fn grown(len: usize) -> Option<usize> {
    let next = len.saturating_mul(2).min(u32::MAX as usize);
    (next > len).then_some(next)
}

fn written(mut f: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> String {
    let mut d = vec![0u8; 1024];
    loop {
        let n = f(&mut d).unwrap();
        if n == -1 {
            d.resize(
                grown(d.len()).expect("control result exceeds one K slice"),
                0,
            );
            continue;
        }
        assert!(n >= 0 && n as usize <= d.len());
        d.truncate(n as usize);
        return String::from_utf8(d).unwrap();
    }
}

// Only these interned static strings fit the legacy &'static str fields.
fn intern(s: String) -> &'static str {
    [
        "node._press(e)",
        "controlRun(node,e,node._press)",
        "controlRun(node,e,e=>node._press(e))",
        "if(row.tag!=='input')",
        "if(!row.control)",
        "if(!row.control||row.event?.[0]==='click')",
        ":disabled",
        "[inert],[inert] *",
        ":disabled,[inert],[inert] *",
        "",
        "const active=document.activeElement,pending=[];let last;",
        "{const item=[n,p];if(n===active)last=item;else pending.push(item);}",
        "if(last)pending.push(last);",
        "const pending=[];",
        "pending.push([n,p]);",
    ]
    .into_iter()
    .find(|&v| v == s)
    .expect("unknown control string")
}

impl Hooks {
    fn control_bit(&self, bit: u32) -> bool {
        k::web_control_flags(self.control_mask()).unwrap() & bit != 0
    }
    fn control_fragment(&self, op: u32, arg: bool) -> String {
        written(|d| k::web_control_fragment(self.control_mask(), op, arg as u8, d))
    }
    fn ordinary_k(&self, retire: &str, conditional: bool) -> RowHooks {
        let bits = self.control_mask();
        let mask = k::web_control_row_flags(bits, conditional as u8).unwrap();
        let part = |i| written(|d| k::web_control_ordinary_rows(bits, i, d));
        let mut row = RowHooks {
            attrs: part(0),
            record: part(1),
            binding: part(2),
            listeners: part(4),
            press: intern(part(5)),
            click: intern(part(6)),
            retired_events: mask & 2048 != 0,
            control_drop: mask & 8192 != 0,
            stable_focus: mask & 4096 != 0,
            control_dispatch: (mask & 1024 != 0).then_some(mask & 512 != 0),
            ..RowHooks::default()
        };
        row.retire = part(7);
        row.retire.push_str(retire);
        row
    }
    fn text_k(&self, hooks: &mut RowHooks) {
        let part = |i| {
            let (tag, index) = self.reader.map_or((5, 0), |r| r.parts());
            written(|d| k::web_control_text_parts(self.control_mask(), tag, index, i, d))
        };
        hooks.text_input = true;
        hooks.attrs = part(0);
        hooks.record = part(1);
        hooks.binding = part(2);
        let rebind = part(3);
        hooks.rebind = (!rebind.is_empty()).then_some(rebind);
        hooks.listeners.push_str(&part(4));
        hooks.press = intern(part(5));
        hooks.click = intern(part(6));
    }
}
