// Borrow all public fields afresh. Callers may have edited the tree.
#[derive(Default)]
struct TreeLoan<'a> {
    nodes: Vec<&'a CstNode>,
    events: Vec<u32>,
    bytes: Vec<u8>,
}

impl<'a> TreeLoan<'a> {
    fn encode(&mut self, node: &'a CstNode) {
        self.nodes.push(node);
        let (start, end) = (node.start as u64, node.end as u64);
        self.events.extend([
            0,
            node.kind as u32,
            start as u32,
            (start >> 32) as u32,
            end as u32,
            (end >> 32) as u32,
        ]);
        for child in &node.children {
            match child {
                CstChild::Node(n) => self.encode(n),
                CstChild::Token(t) => {
                    let lo = self.bytes.len().try_into().unwrap();
                    self.bytes.extend_from_slice(t.text.as_bytes());
                    let hi = self.bytes.len().try_into().unwrap();
                    self.bytes.push(0);
                    self.events.extend([1, 0, lo, 0, hi, 0]);
                }
            }
        }
        self.events.extend([2, 0, 0, 0, 0, 0]);
    }
}

impl CstNode {
    fn query(&self, offset: usize) -> ([u32; 4], Option<&Self>, Vec<u8>) {
        let mut loan = TreeLoan::default();
        loan.encode(self);
        let mut stack = vec![0; loan.nodes.len()];
        let mut state = [0; 4];
        let mut out = vec![0; loan.bytes.len()];
        let r = syntax_ffi::cs_cst_query(
            &loan.events,
            &loan.bytes,
            offset as u64,
            &mut stack,
            &mut state,
            &mut out,
        )
        .unwrap();
        assert_eq!(r.status, 0);
        out.truncate(r.value as usize);
        (state, loan.nodes.get(state[2] as usize).copied(), out)
    }

    /// Reconstruct leaf text in tree order.
    pub fn text(&self) -> String {
        String::from_utf8(self.query(0).2).unwrap()
    }

    /// Count all descendant tokens.
    pub fn token_count(&self) -> usize {
        self.query(0).0[1] as usize
    }

    /// Count all nodes including the root.
    pub fn node_count(&self) -> usize {
        self.query(0).0[0] as usize
    }

    /// Check direct opening and closing token children.
    pub fn is_balanced(&self) -> bool {
        self.query(0).0[3] != 0
    }

    /// Return the deepest node covering this byte.
    pub fn node_at(&self, offset: usize) -> Option<&Self> {
        self.query(offset).1
    }
}
