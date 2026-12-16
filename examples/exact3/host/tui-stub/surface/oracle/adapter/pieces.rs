// The Plan count limit applies to a single field. Keep absolute offsets
// in the host's address space, including when a tree spans many loans.
const PAGE: usize = 64 * 1024;
struct Piece {
    start: usize,
    end: usize,
    next: usize,
    meta: [u64; 3],
}

struct Pieces {
    nodes: Vec<Piece>,
    cursor: [usize; 66],
    arity: usize,
    used: usize,
}

impl Pieces {
    fn read(raw: &[u8]) -> Result<Self, (u32, usize, u32, u32)> {
        let mut state = [0; 71];
        let mut parents = [0; 65];
        let mut nodes: Vec<Piece> = Vec::new();
        let mut offset = 0;
        loop {
            let depth = state[0] as usize;
            let rest = &raw[offset..];
            let window = &rest[..rest.len().min(exact_plan::bytes::MAX_COUNT + 5)];
            let result = ffi::tui_args_piece(window, &mut state).unwrap();
            let [next, consumed, tag, count, bits, arity, ..] = state;
            let end = offset + consumed as usize;
            if !matches!(result, 0 | 0xfffffffc) {
                return Err((result, end, tag as u32, count as u32));
            }
            let index = nodes.len();
            nodes.push(Piece {
                start: offset,
                end,
                next: index + 1,
                meta: [tag, count, bits],
            });
            if next as usize > depth {
                parents[depth] = index;
            }
            for d in next as usize..depth {
                nodes[parents[d]].next = index + 1;
            }
            if result == 0 {
                let mut cursor = [0; 66];
                cursor[0] = usize::from(nodes[0].meta[0] == 6);
                return Ok(Self {
                    nodes,
                    cursor,
                    arity: arity as usize,
                    used: end,
                });
            }
            offset = end;
        }
    }

    fn take(&mut self, depth: usize) -> usize {
        let i = self.cursor[depth];
        self.cursor[depth] = self.nodes[i].next;
        self.cursor[depth + 1] = i + 1;
        i
    }
}
