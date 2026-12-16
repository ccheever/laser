use ses_bindings as k;

#[derive(Default)]
pub(super) struct History(Vec<Edit>, Vec<k::SesSelectEdit>);

impl History {
    pub(super) fn len(&self) -> usize {
        k::ses_select_len(&self.1).unwrap() as usize
    }

    pub(super) fn truncate(&mut self, count: usize) {
        let n = k::ses_select_truncate(&mut self.1, count.try_into().unwrap_or(u32::MAX)).unwrap()
            as usize;
        self.0.truncate(n);
        self.1.truncate(n);
    }

    pub(super) fn current(&self) -> Option<&Identity> {
        let ticket = k::ses_select_current(&self.1, self.len() as u32).unwrap();
        self.0.get(ticket.checked_sub(1)? as usize)?.mount.as_ref()
    }

    fn push(
        &mut self,
        after: (usize, usize),
        mount: Option<Identity>,
        caller_graph: Option<String>,
        plan_digest: Option<[u8; 32]>,
    ) {
        let ticket = if mount.is_some() {
            (self.len() + 1).try_into().unwrap()
        } else {
            0
        };
        let packed = selection_bytes::pack(mount.as_ref());
        let mut debug = vec![0; packed.len().max(128)];
        loop {
            let used = k::ses_select_mount(&packed, &mut debug).unwrap();
            if used != -1 {
                debug.truncate(used.try_into().unwrap());
                break;
            }
            debug.resize(debug.len() * 2, 0);
        }
        let row = k::ses_select_history(
            self.1.last().map_or(0, |r| r.digest),
            after.0 as u64,
            after.1 as u64,
            ticket,
            &debug,
            caller_graph.as_deref().unwrap_or_default().as_bytes(),
            caller_graph.is_some(),
        )
        .unwrap();
        self.1.push(row);
        self.0.push(Edit {
            after,
            digest: row.digest,
            mount,
            caller_graph,
            plan_digest,
        });
    }

    pub(super) fn before(&self, at: (usize, usize)) -> usize {
        k::ses_select_before(&self.1, at.0 as u64, at.1 as u64).unwrap() as usize
    }

    pub(super) fn includes(&self, at: (usize, usize), count: usize) -> bool {
        k::ses_select_includes(
            &self.1,
            at.0 as u64,
            at.1 as u64,
            count.try_into().unwrap_or(u32::MAX),
        )
        .unwrap()
    }

    pub(super) fn checkpoint(&self, (turns, digest): (u64, u64), count: usize) -> String {
        let mut dst = [0; 2];
        assert!(k::ses_select_checkpoint(
            &self.1,
            turns,
            digest,
            count.try_into().unwrap(),
            &mut dst
        )
        .unwrap());
        crate::api::checkpoint(dst[0], dst[1])
    }
}

// Host projection from session/host/oracle/adapter/identity.rs
mod selection_bytes {
    use super::{Identity, Place, SourceIdentity};

    fn word(dst: &mut Vec<u8>, n: u32) {
        dst.extend(n.to_le_bytes())
    }
    fn string(dst: &mut Vec<u8>, s: &str) {
        word(dst, u32::try_from(s.len()).unwrap());
        dst.extend(s.as_bytes());
    }
    fn place(dst: &mut Vec<u8>, p: &Place) {
        string(dst, &p.file);
        word(dst, p.start);
        word(dst, p.end);
    }
    fn source(dst: &mut Vec<u8>, s: &SourceIdentity) {
        place(dst, &s.place);
        string(dst, &s.revision);
        dst.push(s.slice.is_some() as u8);
        if let Some(text) = &s.slice {
            string(dst, text)
        }
    }
    pub fn pack(id: Option<&Identity>) -> Vec<u8> {
        let mut dst = vec![];
        let Some(id) = id else { return dst };
        place(&mut dst, &id.place);
        string(&mut dst, &id.revision);
        word(&mut dst, id.keys.len().try_into().unwrap());
        for key in &id.keys {
            string(&mut dst, key)
        }
        dst.push(id.anchor.is_some() as u8);
        if let Some((name, v)) = &id.anchor {
            string(&mut dst, name);
            string(&mut dst, v)
        }
        dst.push(id.use_id.is_some() as u8);
        if let Some(n) = id.use_id {
            word(&mut dst, n)
        }
        dst.push(id.call.is_some() as u8);
        if let Some(call) = &id.call {
            source(&mut dst, call)
        }
        dst.push(id.enclosing.is_some() as u8);
        if let Some(rows) = &id.enclosing {
            word(&mut dst, rows.len().try_into().unwrap());
            for row in rows {
                source(&mut dst, row)
            }
        }
        dst
    }
}
