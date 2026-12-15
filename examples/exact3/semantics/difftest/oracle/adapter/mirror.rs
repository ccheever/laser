use crate::dt_ffi as k;

#[derive(Default)]
pub(crate) struct Mirror {
    header: [u32; 3],
    nodes: Vec<u32>,
    edges: Vec<u32>,
    bytes: Vec<u8>,
}

impl Mirror {
    pub(crate) fn apply(&mut self, input: &[u8]) -> Result<(), String> {
        let size = |kind| {
            k::dt_mirror_capacity(&self.header, input.len().try_into().unwrap(), kind)
                .unwrap()
                .try_into()
                .unwrap()
        };
        self.nodes.resize(size(0), 0);
        self.bytes.resize(size(1), 0);
        self.edges.resize(size(2), 0);
        let status = k::dt_mirror_apply(
            input,
            &mut self.header,
            &mut self.nodes,
            &mut self.edges,
            &mut self.bytes,
        )
        .unwrap();
        if status == 0 {
            return Ok(());
        }
        if status >> 32 == 7 {
            panic!("root insertion past the end");
        }
        let mut msg = [0; 80];
        let len = k::dt_mirror_message(status, &mut msg).unwrap();
        Err(std::str::from_utf8(&msg[..usize::try_from(len).unwrap()])
            .unwrap()
            .into())
    }

    fn span(&self, start: u32, len: u32) -> &str {
        std::str::from_utf8(&self.bytes[start as usize..(start + len) as usize]).unwrap()
    }

    pub(crate) fn test_id(&self, id: exact_core::SlotId) -> Option<&str> {
        let span = k::dt_mirror_test_id(&self.header, &self.nodes, id.slot).unwrap();
        (span != u64::MAX).then(|| self.span((span >> 32) as u32, span as u32))
    }

    pub(crate) fn preorder(&self) -> Vec<(exact_core::SlotId, &str)> {
        let mut n = 0usize;
        loop {
            n = k::dt_mirror_capacity(&self.header, n.try_into().unwrap(), 3).unwrap() as usize;
            let mut rows = vec![0; 4 * n];
            let mut stack = vec![0; 2 * (n + 1)];
            let count = k::dt_mirror_preorder(
                &self.header,
                &self.nodes,
                &self.edges,
                &mut stack,
                &mut rows,
            )
            .unwrap();
            if count < 0 {
                continue;
            }
            return rows[..4 * count as usize]
                .chunks_exact(4)
                .map(|r| {
                    (
                        exact_core::SlotId {
                            slot: r[0],
                            generation: r[1],
                        },
                        self.span(r[2], r[3]),
                    )
                })
                .collect();
        }
    }
}
