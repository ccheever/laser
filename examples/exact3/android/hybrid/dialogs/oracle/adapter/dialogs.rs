use crate::ah_k as k;
fn unpack(p: &[u32]) -> Vec<(u32, u32)> {
    p.chunks_exact(2).map(|p| (p[0], p[1])).collect()
}
impl DialogHostState {
    pub fn is_open(&self, id: u32) -> bool {
        k::ah_dialogs_is_open(&loan::stack(&self.open), id).unwrap()
    }
    pub fn open_ids(&self) -> Vec<u32> {
        let mut ids = vec![0; self.open.len()];
        let n = k::ah_dialogs_open_ids(&loan::stack(&self.open), &mut ids).unwrap();
        ids.truncate(n as usize);
        ids
    }
    pub(crate) fn has_pending_open(&self) -> bool {
        k::ah_dg_pending(&loan::stack(&self.open), &loan::queue(self)).unwrap()
    }
    pub fn open_dialog(&mut self, s: &Snapshot, id: u32) -> bool {
        let v = loan::stack(&self.open);
        let [p, g, c, i] = loan::live(s, id);
        let mut out = vec![0; v.len() + 2];
        let n = k::ah_dialogs_open_dialog(&v, id, p, g, c, i, &mut out).unwrap();
        if n == 0 {
            return false;
        }
        self.open.publish(&out[..n as usize], 0);
        self.projection_dirty = true;
        true
    }
    pub fn close_dialog(&mut self, id: u32) -> Option<Vec<(u32, u32)>> {
        let v = loan::stack(&self.open);
        let mut out = vec![0; v.len()];
        let n = k::ah_dialogs_close_dialog(&v, id, &mut out).unwrap();
        if n == 0 {
            return None;
        }
        let ret = self.open.publish(&out, n);
        self.projection_dirty = true;
        Some(unpack(ret))
    }
    pub fn reconcile(&mut self, s: &Snapshot) -> (Vec<(u32, u32)>, bool) {
        let v = loan::stack(&self.open);
        let live: Vec<_> = self
            .open
            .iter()
            .flat_map(|(id, _)| loan::live(s, id))
            .collect();
        let mut out = vec![0; v.len()];
        let n = k::ah_dialogs_reconcile(&v, &live, &mut out).unwrap();
        let ret = self.open.publish(&out, n);
        self.projection_dirty |= n != 0;
        (unpack(ret), n != 0)
    }
    pub(crate) fn update_hidden_roots(
        &mut self,
        s: &Snapshot,
        r: Option<&Revision>,
        whole: bool,
    ) -> Vec<u32> {
        let (v, _) = loan::scene(s, self, r, whole, false, None, &[]);
        let mut out = vec![0; v.len() + 2];
        assert!(k::ah_dg_roots(&v, &mut out).unwrap());
        self.projection_dirty = out[0] != 0;
        let n = v[0] as usize;
        let ids: Vec<u32> = v[18..18 + 26 * n]
            .chunks_exact(26)
            .map(|row| row[0])
            .collect();
        self.hidden_roots.publish(&ids, &out[2..2 + n]);
        out[2 + n..2 + n + out[1] as usize].to_vec()
    }
    #[cfg(exact_hrefs)]
    pub(crate) fn blocks_background_node(&self, s: &Snapshot, id: u32) -> bool {
        let (v, _) = loan::scene(s, self, None, false, false, None, &[]);
        k::ah_dg_blocks(&v, id).unwrap()
    }
    pub fn clear_cache(&mut self) {
        let mut m = [
            self.hidden_roots.ids().len() as u32,
            self.last_tail.len() as u32,
            self.projection_dirty as u32,
        ];
        assert!(k::ah_dialogs_clear_cache(&mut m).unwrap());
        if m[0] == 0 {
            self.hidden_roots.clear();
        }
        assert_eq!(m[1], 0);
        self.last_tail.clear();
        self.projection_dirty = m[2] != 0;
    }
    pub fn is_commanded_dialog(s: &Snapshot, id: u32) -> bool {
        k::ah_dialogs_is_commanded_dialog(loan::commanded(s, id)).unwrap()
    }
}
pub fn classify_press(s: &Snapshot, id: u32) -> DialogPressAction {
    let [p, o, c, r, t, i, a] = loan::press(s, id);
    let mut d = [0; 2];
    match k::ah_dialogs_classify_press(p, o, c, r, t, i, a, &mut d).unwrap() {
        0 => DialogPressAction::Ordinary,
        1 => DialogPressAction::AlertAction { owner: d[0] },
        2 => DialogPressAction::Invoker {
            target: d[0],
            command: d[1],
        },
        _ => unreachable!(),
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
    let (x, data) = loan::scene(s, st, None, whole, force, Some(tests), &st.last_tail);
    let capacity = k::ah_dg_capacity(x[0], x[3], data.len().try_into().unwrap()).unwrap();
    assert_ne!(capacity, u64::MAX);
    let mut work = vec![0; (capacity >> 32) as usize];
    let mut dst = vec![0; capacity as u32 as usize];
    let code = k::ah_dialogs_encode_dialog_tail(&x, &data, &mut work, &mut dst).unwrap();
    assert_ne!(code, u64::MAX);
    dst.truncate(code as u32 as usize);
    buf.extend(&dst);
    match code >> 32 {
        0 => (),
        1 => st.last_tail.clear(),
        2 => {
            st.last_tail.clear();
            st.last_tail.extend(&dst);
        }
        _ => unreachable!(),
    }
    st.projection_dirty = false;
}
fn tail(s: &[u8], prefix: bool) -> Option<(DialogTail, usize)> {
    let mut d = vec![0; 3 + s.len() / 2];
    let n = if prefix {
        k::ah_dialogs_decode_dialog_tail_prefix(s, &mut d)
    } else {
        k::ah_dialogs_decode_dialog_tail(s, &mut d)
    }
    .unwrap();
    if n == 0 {
        return None;
    }
    let mut words = d[..n as usize].iter().copied();
    let mut next = || words.next().unwrap();
    let text = |i: u32, n: u32| {
        String::from_utf8(s[i as usize..i as usize + n as usize].to_vec()).unwrap()
    };
    let consumed = next() as usize;
    let mut dialogs = Vec::new();
    for _ in 0..next() {
        let mut row = DialogTailRow {
            node: next(),
            generation: next(),
            kind: next() as u8,
            commanded: next() != 0,
            closedby: next() as u8,
            open: next() != 0,
            title: text(next(), next()),
            message: text(next(), next()),
            actions: Vec::new(),
        };
        for _ in 0..next() {
            row.actions.push(DialogTailAction {
                node: next(),
                generation: next(),
                style: next() as u8,
                enabled: next() != 0,
                title: text(next(), next()),
                test_id: text(next(), next()),
            });
        }
        dialogs.push(row);
    }
    let open_stack = (0..next()).map(|_| next()).collect();
    Some((
        DialogTail {
            dialogs,
            open_stack,
        },
        consumed,
    ))
}
pub fn decode_dialog_tail(s: &[u8]) -> Option<DialogTail> {
    tail(s, false).map(|p| p.0)
}
pub fn decode_dialog_tail_prefix(s: &[u8]) -> Option<(DialogTail, usize)> {
    tail(s, true)
}
