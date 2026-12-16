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
        let row = k::ses_select_history(
            self.1.last().map_or(0, |r| r.digest),
            after.0 as u64,
            after.1 as u64,
            ticket,
            format!("{mount:?}").as_bytes(),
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
