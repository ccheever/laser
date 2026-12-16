fn single_value(code: &[u8]) -> Option<exact_plan::bytecode::Instruction> {
    let mut row = [0; 6];
    k::ses_edit_single(code, &mut row)
        .unwrap()
        .then(|| exact_plan::bytecode::Instruction {
            pc: row[0].try_into().unwrap(),
            op: Opcode::from_wire(row[1].try_into().unwrap()).unwrap(),
            args: [row[2], row[3], row[4]],
            number: f64::from_bits(row[5]),
        })
}

fn numeric_argument(value: &Expr) -> bool {
    fn tag(value: &Expr) -> u32 {
        match value {
            Expr::Number(..) => 1,
            Expr::Unary(contract_syntax::UnOp::Neg, ..) => 2,
            Expr::Unary(contract_syntax::UnOp::Not, ..) => 3,
            _ => 0,
        }
    }
    let child = match value {
        Expr::Unary(_, child, _) => tag(child),
        _ => 0,
    };
    k::ses_edit_numeric(tag(value), child).unwrap()
}

pub(super) struct Calls<'a> {
    paths: EditPaths,
    keys: Vec<u32>,
    order: Vec<u32>,
    origin: Vec<u32>,
    nodes: Vec<&'a Node>,
}
impl<'a> Calls<'a> {
    pub(super) fn new(files: &'a SourceFiles<'_>, mut visit: impl FnMut()) -> Self {
        let paths = EditPaths::new(files.keys());
        let mut walk = Vec::new();
        let mut borrowed = Vec::new();
        for (rank, (_, (_, file))) in files.iter().enumerate() {
            for node in nodes(file) {
                let (tag, count) = match node {
                    Node::Use { args, .. } => (1, args.len().try_into().unwrap()),
                    _ => (0, 0),
                };
                let pos = node.span();
                walk.extend([
                    tag,
                    (rank + 1).try_into().unwrap(),
                    pos.line,
                    pos.col,
                    count,
                ]);
                borrowed.push(node);
            }
        }
        let mut keys = vec![0; borrowed.len() * 3];
        let mut origin = vec![0; borrowed.len() * 2];
        let mut order = vec![0; borrowed.len()];
        let n: usize = k::ses_edit_capture(&walk, &mut keys, &mut origin, &mut order)
            .unwrap()
            .try_into()
            .unwrap();
        keys.truncate(n * 3);
        origin.truncate(n * 2);
        order.truncate(n);
        for _ in 0..n {
            visit();
        }
        Self {
            paths,
            keys,
            order,
            origin,
            nodes: borrowed,
        }
    }
    fn get(&self, path: &Path, head: Span) -> Option<(Span, &'a [Attr])> {
        let file = self.paths.find(path)?;
        let n = k::ses_edit_get(
            &self.keys,
            &self.order,
            file.try_into().unwrap(),
            head.line,
            head.col,
        )
        .unwrap();
        assert!(n >= 0);
        if n == 0 {
            return None;
        }
        let at = (n as usize - 1) * 2;
        let Node::Use { span, args, .. } = self.nodes[self.origin[at] as usize - 1] else {
            unreachable!()
        };
        Some((*span, &args[..self.origin[at + 1] as usize]))
    }
}

// The original test also runs a prefix scan with this two-coordinate
// predicate. Ask the same K index reader to compare a one-row site.
fn same_start(a: Span, b: Span) -> bool {
    k::ses_edit_get(&[0, a.line, a.col], &[0], 0, b.line, b.col).unwrap() == 1
}

struct EditPaths {
    keys: Vec<u32>,
    bytes: Vec<u8>,
}
impl EditPaths {
    fn new<'a>(files: impl Iterator<Item = &'a PathBuf>) -> Self {
        use std::os::unix::ffi::OsStrExt;
        let mut keys = Vec::new();
        let mut bytes = Vec::new();
        for path in files {
            let raw = path.as_os_str().as_bytes();
            keys.extend([
                u32::try_from(bytes.len()).unwrap(),
                u32::try_from(raw.len()).unwrap(),
            ]);
            bytes.extend(raw);
        }
        Self { keys, bytes }
    }
    fn find(&self, key: &Path) -> Option<usize> {
        use std::os::unix::ffi::OsStrExt;
        let n = k::ses_edit_rank(&self.keys, &self.bytes, key.as_os_str().as_bytes()).unwrap();
        usize::try_from(n).unwrap().checked_sub(1)
    }
}
