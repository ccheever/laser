use crate::ah_trace::emit;
fn record(tag: u32, x: &[u32], y: &[u32]) {
    emit(tag, &words(x), &words(y));
}
pub fn decode_dialog_tail(s: &[u8]) -> Option<DialogTail> {
    let r = orig_decode_dialog_tail(s);
    emit(
        1,
        s,
        &r.as_ref()
            .map_or_else(Vec::new, |t| words(&answered(t, s.len()))),
    );
    r
}
pub fn decode_dialog_tail_prefix(s: &[u8]) -> Option<(DialogTail, usize)> {
    let r = orig_decode_dialog_tail_prefix(s);
    emit(
        2,
        s,
        &r.as_ref()
            .map_or_else(Vec::new, |(t, n)| words(&answered(t, *n))),
    );
    r
}
pub fn classify_press(s: &Snapshot, id: u32) -> DialogPressAction {
    let r = orig_classify_press(s, id);
    let y = match r {
        DialogPressAction::Ordinary => vec![0],
        DialogPressAction::AlertAction { owner } => vec![1, owner],
        DialogPressAction::Invoker { target, command } => vec![2, target, command],
    };
    record(3, &loan::press(s, id), &y);
    r
}
impl DialogHostState {
    pub fn is_open(&self, id: u32) -> bool {
        let r = self.orig_is_open(id);
        let mut v = vec![id];
        v.extend(loan::stack(&self.open));
        record(4, &v, &[r as u32]);
        r
    }
    pub fn open_ids(&self) -> Vec<u32> {
        let r = self.orig_open_ids();
        record(5, &loan::stack(&self.open), &r);
        r
    }
    pub(crate) fn has_pending_open(&self) -> bool {
        let r = self.orig_has_pending_open();
        let mut v = vec![2 * self.open.len() as u32];
        v.extend(loan::stack(&self.open));
        v.extend(loan::queue(self));
        record(6, &v, &[r as u32]);
        r
    }
    pub fn open_dialog(&mut self, s: &Snapshot, id: u32) -> bool {
        let mut v = vec![id];
        v.extend(loan::live(s, id));
        v.extend(loan::stack(&self.open));
        let r = self.orig_open_dialog(s, id);
        record(
            7,
            &v,
            &if r {
                loan::stack(&self.open)
            } else {
                Vec::new()
            },
        );
        r
    }
    pub fn close_dialog(&mut self, id: u32) -> Option<Vec<(u32, u32)>> {
        let mut v = vec![id];
        v.extend(loan::stack(&self.open));
        let r = self.orig_close_dialog(id);
        let mut y = vec![];
        if let Some(ret) = &r {
            y.push(2 * ret.len() as u32);
            y.extend(loan::stack(&self.open));
            y.extend(loan::stack(ret));
        }
        record(8, &v, &y);
        r
    }
    pub fn reconcile(&mut self, s: &Snapshot) -> (Vec<(u32, u32)>, bool) {
        let mut v = loan::stack(&self.open);
        for &(id, _) in &self.open {
            v.extend(loan::live(s, id));
        }
        let r = self.orig_reconcile(s);
        let mut y = vec![2 * r.0.len() as u32];
        y.extend(loan::stack(&self.open));
        y.extend(loan::stack(&r.0));
        record(9, &v, &y);
        r
    }
    pub(crate) fn update_hidden_roots(
        &mut self,
        s: &Snapshot,
        r: Option<&Revision>,
        whole: bool,
    ) -> Vec<u32> {
        let (v, _) = loan::scene(s, self, r, whole, false, None, &[]);
        let flipped = self.orig_update_hidden_roots(s, r, whole);
        let mut y = vec![self.projection_dirty as u32, flipped.len() as u32];
        for j in 0..v[0] as usize {
            y.push(self.hidden_roots.contains(&v[18 + j * 26]) as u32);
        }
        y.extend(&flipped);
        record(10, &v, &y);
        flipped
    }
    pub(crate) fn blocks_background_node(&self, s: &Snapshot, id: u32) -> bool {
        let (mut v, _) = loan::scene(s, self, None, false, false, None, &[]);
        let r = self.orig_blocks_background_node(s, id);
        v.push(id);
        record(11, &v, &[r as u32]);
        r
    }
    pub fn clear_cache(&mut self) {
        let v = [
            self.hidden_roots.len() as u32,
            self.last_tail.is_some() as u32,
            self.projection_dirty as u32,
        ];
        self.orig_clear_cache();
        record(
            12,
            &v,
            &[
                self.hidden_roots.len() as u32,
                self.last_tail.is_some() as u32,
                self.projection_dirty as u32,
            ],
        );
    }
    pub fn is_commanded_dialog(s: &Snapshot, id: u32) -> bool {
        let r = Self::orig_is_commanded_dialog(s, id);
        record(13, &[loan::commanded(s, id)], &[r as u32]);
        r
    }
}
pub(crate) fn encode_dialog_tail(
    buf: &mut Vec<u8>,
    whole: bool,
    force: bool,
    s: &Snapshot,
    tests: &std::collections::HashMap<u32, String>,
    st: &mut DialogHostState,
) {
    let prior = st.last_tail.as_ref().map(wire).unwrap_or_default();
    let (v, data) = loan::scene(s, st, None, whole, force, Some(tests), &prior);
    let mut x = words(&[v.len() as u32]);
    x.extend(words(&v));
    x.extend(data);
    let p = buf.len();
    orig_encode_dialog_tail(buf, whole, force, s, tests, st);
    let mut y = words(&[st.projection_dirty as u32, st.last_tail.is_some() as u32]);
    y.extend(&buf[p..]);
    emit(14, &x, &y);
}
