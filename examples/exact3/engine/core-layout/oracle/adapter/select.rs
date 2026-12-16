use super::*;
use crate::CoreLayoutDriver;

impl CoreLayoutDriver {
    pub(crate) fn refresh_select(&mut self, id: SlotId, key: NodeKey) {
        let mut parent = None;
        let mut stage = 0;
        loop {
            stage = cl_abi::cl_select_refresh(stage, parent.is_some()).unwrap();
            match stage {
                0 => break,
                1 => self.refresh_leaf(id, key),
                2 => parent = self.job.tree().parent(key),
                3 => self.job.mark_dirty(parent.unwrap()),
                _ => unreachable!(),
            }
        }
    }

    pub(super) fn option_labels(&self, id: SlotId, kind: LayoutKind) -> Option<Rc<str>> {
        let select = self.nodes.find(&crate::slot_key(id));
        let current = self.reservations.entry(&id).unwrap_or("");
        let children = || {
            select
                .iter()
                .flat_map(|n| n.captions.iter())
                .flat_map(|ids| ids.iter())
        };
        let mut rows = Vec::new();
        let mut bytes = Vec::new();
        let mut wide = current.len() > 4096;
        for child in children() {
            if wide || rows.len() >= 4095 {
                wide = true;
                break;
            }
            if let Some(n) = self.nodes.find(&crate::slot_key(*child)) {
                let r = self.reservations.entry(child).unwrap_or("");
                if bytes
                    .len()
                    .saturating_add(n.text.len())
                    .saturating_add(r.len())
                    > 4096
                {
                    wide = true;
                    break;
                }
                rows.extend([1, n.text.len() as u32, r.len() as u32]);
                bytes.extend_from_slice(n.text.as_bytes());
                bytes.extend_from_slice(r.as_bytes());
            } else {
                rows.extend([0, 0, 0]);
            }
        }
        if wide {
            if cl_abi::cl_option_labels(
                kind as u32,
                self.native_button_sizing,
                select.is_some(),
                &[],
                &[],
                &[],
                &mut [],
            )
            .unwrap()
                == 1u64 << 32
            {
                return None;
            }
            let mut state = [0];
            let mut result = Vec::new();
            let mut part = [0; 4097];
            let mut feed = |finish: bool, title: &str, reserved: &str| {
                // A final lookahead byte distinguishes a longer current
                // value without rescanning it for each short caption.
                let total = if finish {
                    current.len()
                } else {
                    title.len().max(reserved.len())
                }
                .max(1);
                for at in (0..total).step_by(4096) {
                    let range = |s: &str| at.min(s.len())..(at + 4096).min(s.len());
                    let limit = at + 4096 + usize::from(!finish && at + 4096 >= total);
                    let used = cl_abi::cl_label_chunk(
                        finish,
                        at + 4096 >= total,
                        !title.is_empty(),
                        !reserved.is_empty(),
                        &title.as_bytes()[range(title)],
                        &reserved.as_bytes()[range(reserved)],
                        &current.as_bytes()[at.min(current.len())..limit.min(current.len())],
                        &mut state,
                        &mut part,
                    )
                    .unwrap();
                    result.extend_from_slice(&part[..used as usize]);
                }
            };
            for child in children() {
                if let Some(n) = self.nodes.find(&crate::slot_key(*child)) {
                    feed(false, &n.text, self.reservations.entry(child).unwrap_or(""));
                }
            }
            feed(true, "", "");
            return Some(Rc::from(core::str::from_utf8(&result).unwrap()));
        }
        let labels = |dst: &mut [u8]| {
            cl_abi::cl_option_labels(
                kind as u32,
                self.native_button_sizing,
                select.is_some(),
                current.as_bytes(),
                &rows,
                &bytes,
                dst,
            )
            .unwrap()
        };
        let size = labels(&mut []);
        if size == 1u64 << 32 {
            return None;
        }
        let mut result = vec![0; u32::try_from(size).unwrap() as usize];
        assert_eq!(labels(&mut result), size);
        Some(Rc::from(core::str::from_utf8(&result).unwrap()))
    }
}

impl CoreLeaf {
    pub(super) fn select_width(
        &self,
        default: i32,
        font: MeasureFont<'_>,
    ) -> Result<i32, LeafFailure> {
        let mut cache = self
            .intrinsic
            .get()
            .map_or([0, 0], |(m, _)| [1, m.width as u32]);
        let mut reply = 0;
        let mut widest = 0;
        let mut failure = None;
        loop {
            match cl_abi::cl_select_measure(self.kind as u32, default, reply, widest, &mut cache)
                .unwrap()
            {
                0 => return Ok(default),
                1 => match self.reservation_bounds(&self.measurer.borrow(), font) {
                    Ok(None) => reply = 1,
                    Ok(Some((w, _))) => {
                        widest = w;
                        reply = 2;
                    }
                    Err(e) => {
                        failure = Some(e);
                        reply = 3;
                    }
                },
                2 => return Ok(cache[1] as i32),
                3 => {
                    let m = Measurement {
                        width: cache[1] as i32,
                        ..Measurement::default()
                    };
                    self.intrinsic.set(Some((m, m)));
                    return Ok(m.width);
                }
                4 => return Err(failure.unwrap()),
                _ => unreachable!(),
            }
        }
    }
}
