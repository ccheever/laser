//! @ref LLP 0046.019#revision — expose the validated u64 computation
//! as data. Indices name earlier nodes. Assignments rebind a local only
//! after the complete right side has been translated.
use laser_ir::{IrFunction, IrStmt, LocalId, PureExpr, ScalarTy, Ty};
use laser_syntax::BinOp;

const WORD: Ty = Ty::Scalar(ScalarTy::U64);
const LIMIT: usize = 256;
type Result<T> = std::result::Result<T, &'static str>;

// Closed operation tags are chosen by the extractor, never by source text.
// One set of indices feeds both the public query and the model.
struct Node {
    tag: &'static str,
    op: Option<&'static str>,
    args: Vec<u64>,
}

impl Node {
    fn new(tag: &'static str, args: &[u64]) -> Self {
        Self {
            tag,
            op: None,
            args: args.to_vec(),
        }
    }
    fn operation(tag: &'static str, op: &'static str, args: &[usize]) -> Self {
        Self {
            tag,
            op: Some(op),
            args: args.iter().map(|&i| i as u64).collect(),
        }
    }
    fn json(&self) -> String {
        let mut fields = vec![format!("{:?}", self.tag)];
        if let Some(op) = self.op {
            fields.push(format!("{op:?}"));
        }
        fields.extend(self.args.iter().map(u64::to_string));
        format!("[{}]", fields.join(","))
    }
    fn lean(&self) -> String {
        let mut fields = vec![format!(".{}", self.tag)];
        if let Some(op) = self.op {
            fields.push(format!(".{op}"));
        }
        fields.extend(self.args.iter().map(u64::to_string));
        fields.join(" ")
    }
}

pub(super) struct Computation {
    nodes: Vec<Node>,
    pub(super) results: Vec<usize>,
}

impl Computation {
    pub(super) fn lean(&self) -> String {
        format!(
            "[{}]",
            self.nodes
                .iter()
                .map(Node::lean)
                .collect::<Vec<_>>()
                .join(",")
        )
    }
}

struct Body {
    nodes: Vec<Node>,
    locals: Vec<Option<usize>>,
}

impl Body {
    fn push(&mut self, node: Node) -> Result<usize> {
        let id = self.nodes.len();
        if id >= LIMIT {
            return Err("machine proof input exceeds 256 nodes");
        }
        self.nodes.push(node);
        Ok(id)
    }

    fn bind(&mut self, dst: LocalId, id: usize) -> Result<()> {
        *self.locals.get_mut(dst.0 as usize).ok_or("unknown local")? = Some(id);
        Ok(())
    }

    fn expr(&mut self, value: &PureExpr) -> Result<usize> {
        use BinOp::*;
        if value.ty() != WORD {
            return Err("machine proof expects u64 operands");
        }
        match value {
            PureExpr::Int(n, ..) if u64::try_from(*n).is_ok() => {
                self.push(Node::new("lit", &[*n as u64]))
            }
            PureExpr::Local(id, ..) => self
                .locals
                .get(id.0 as usize)
                .copied()
                .flatten()
                .ok_or("uninitialized machine proof local"),
            PureExpr::Binary { op, lhs, rhs, .. } => {
                let x = self.expr(lhs)?;
                if matches!(op, Shl | Shr) {
                    let PureExpr::Int(k @ 0..=63, WORD, _) = **rhs else {
                        return Err("expected constant shift");
                    };
                    let tag = if *op == Shl { "left" } else { "right" };
                    return self.push(Node::new(tag, &[x as u64, k as u64]));
                }
                let tag = match op {
                    WrapAdd => "add",
                    WrapSub => "sub",
                    WrapMul => "mul",
                    BitAnd => "band",
                    BitOr => "bor",
                    BitXor => "xor",
                    _ => return Err("unsupported machine proof operator"),
                };
                let y = self.expr(rhs)?;
                self.push(Node::operation("binary", tag, &[x, y]))
            }
            _ => Err("unsupported machine proof value"),
        }
    }

    fn result(&mut self, stmts: &[IrStmt]) -> Result<usize> {
        let [
            IrStmt::Return {
                value: Some(expr), ..
            },
        ] = stmts
        else {
            return Err("expected a single machine proof result");
        };
        self.expr(expr)
    }

    fn finish(&mut self, exit: &IrStmt) -> Result<usize> {
        use BinOp::*;
        if let IrStmt::If {
            cond: PureExpr::Binary { op, lhs, rhs, .. },
            then_body,
            else_body,
            ..
        } = exit
        {
            let tag = match op {
                Eq => "eq",
                Ne => "ne",
                Lt => "lt",
                Le => "le",
                Gt => "gt",
                Ge => "ge",
                _ => return Err("unsupported machine proof condition"),
            };
            let x = self.expr(lhs)?;
            let y = self.expr(rhs)?;
            let yes = self.result(then_body)?;
            let no = self.result(else_body)?;
            self.push(Node::operation("select", tag, &[x, y, yes, no]))
        } else {
            self.result(std::slice::from_ref(exit))
        }
    }
}

// The syntax checker accepts a wider set than this proof translation.
pub(super) fn extract(
    f: &IrFunction,
    bytes: u8,
    row: Option<&laser_ir::RecordDef>,
) -> Result<Computation> {
    let param = if bytes == 0 {
        WORD
    } else {
        Ty::Slice {
            elem: ScalarTy::U8,
            writable: false,
        }
    };
    if f.ret_ty != row.map_or(WORD, |r| Ty::Record(r.id))
        || f.params
            .iter()
            .any(|id| f.locals[id.0 as usize].ty != param)
    {
        return Err("unexpected machine proof signature");
    }
    let mut body = Body {
        nodes: Vec::new(),
        locals: vec![None; f.locals.len()],
    };
    if bytes == 0 {
        for (n, &id) in f.params.iter().enumerate() {
            let arg = body.push(Node::new("arg", &[n as u64]))?;
            body.bind(id, arg)?;
        }
    }
    let mut offset = 0;
    let (exit, stmts) = f.body.split_last().ok_or("missing machine proof result")?;
    for stmt in stmts {
        let (dst, id) = match stmt {
            IrStmt::Let { dst, value, .. } | IrStmt::Assign { dst, value, .. } => {
                (*dst, body.expr(value)?)
            }
            IrStmt::SliceReadLe {
                dst,
                slice,
                index: PureExpr::Int(i, ..),
                width: 8,
                signed: false,
                ..
            } if bytes > 0
                && f.params.as_slice() == [*slice]
                && *i == offset
                && offset + 8 <= i128::from(bytes) =>
            {
                offset += 8;
                (*dst, body.push(Node::new("read", &[*i as u64]))?)
            }
            _ => {
                return Err("machine proof requires straight-line u64 bindings and a final result");
            }
        };
        if f.locals.get(dst.0 as usize).map(|v| v.ty) != Some(WORD) {
            return Err("machine proof expects u64 bindings");
        }
        body.bind(dst, id)?;
    }
    if offset != i128::from(bytes) {
        return Err("incomplete machine proof view");
    }
    if let Some(row) = row {
        let IrStmt::Return {
            value: Some(PureExpr::RecordLit { record, fields, .. }),
            ..
        } = exit
        else {
            return Err("expected a record literal");
        };
        if *record != row.id
            || fields.len() != row.fields.len()
            || row.fields.iter().any(|f| f.ty != WORD)
        {
            return Err("machine proof record mismatch");
        }
        let results = fields
            .iter()
            .map(|v| body.expr(v))
            .collect::<Result<Vec<_>>>()?;
        Ok(Computation {
            nodes: body.nodes,
            results,
        })
    } else {
        let result = body.finish(exit)?;
        Ok(Computation {
            nodes: body.nodes,
            results: vec![result],
        })
    }
}

pub fn packet(f: &IrFunction, bytes: u8, row: Option<&laser_ir::RecordDef>) -> Result<String> {
    let params = vec![if bytes == 0 { "u64" } else { "Slice[u8]" }; f.params.len()];
    let Computation { nodes, results } = extract(f, bytes, row)?;
    let encoded = nodes.iter().map(Node::json).collect::<Vec<_>>().join(",");
    if let Some(row) = row {
        let names = row
            .fields
            .iter()
            .map(|f| f.name.as_str())
            .collect::<Vec<_>>();
        let ty = &row.name;
        return Ok(format!(
            r#","proof_input":{{"version":2,"params":{params:?},"returns":"{ty}","u64_fields":{names:?},"nodes":[{}],"results":{results:?}}}"#,
            encoded
        ));
    }
    let result = results[0];
    Ok(format!(
        r#","proof_input":{{"version":1,"params":{params:?},"returns":"u64","nodes":[{}],"result":{result}}}"#,
        encoded
    ))
}
