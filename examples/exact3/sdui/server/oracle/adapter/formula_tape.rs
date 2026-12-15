fn tape(x: &FormulaExpr, t: &mut Vec<u64>, s: &mut Vec<u8>, indices: &mut Vec<u8>) {
    use FormulaExpr::*;
    fn string(s: &mut Vec<u8>, t: &mut Vec<u64>, idx: &mut Vec<u8>, value: &str) {
        idx.extend((t.len() as u32).to_le_bytes());
        t.push(((value.len() as u64) << 32) | s.len() as u64);
        s.extend(value.as_bytes());
    }
    match x {
        Lit(ScalarValue::Number(n)) => t.extend([0, 0, n.to_bits()]),
        Lit(ScalarValue::Bool(b)) => t.extend([0, 1, *b as u64]),
        Lit(ScalarValue::Str(v)) => {
            t.extend([0, 2]);
            string(s, t, indices, v)
        }
        Cell(id) => t.extend([1, *id as u64]),
        Calc(id) => t.extend([2, *id as u64]),
        LoopVar => t.push(3),
        Unary(op, v) => {
            t.extend([4, *op as u64]);
            tape(v, t, s, indices)
        }
        Binary(op, l, r) => {
            t.extend([5, *op as u64]);
            tape(l, t, s, indices);
            tape(r, t, s, indices)
        }
        Ternary(c, l, r) => {
            t.push(6);
            tape(c, t, s, indices);
            tape(l, t, s, indices);
            tape(r, t, s, indices)
        }
        Math(op, args) => {
            t.extend([7, *op as u64, args.len() as u64]);
            for a in args {
                tape(a, t, s, indices)
            }
        }
        Format(v, fmt) => {
            t.extend([8, *fmt as u64]);
            tape(v, t, s, indices)
        }
        Interp(parts) => {
            t.extend([9, parts.len() as u64]);
            for p in parts {
                match p {
                    InterpPart::Literal(v) => {
                        t.push(0);
                        string(s, t, indices, v)
                    }
                    InterpPart::Expr(v) => {
                        t.push(1);
                        tape(v, t, s, indices)
                    }
                }
            }
        }
        TableLookup {
            table,
            row_idx,
            col,
        } => {
            t.extend([10, *table as u64, *col as u64]);
            tape(row_idx, t, s, indices)
        }
        TableCount {
            table,
            col,
            op,
            rhs,
        } => {
            t.extend([11, *table as u64, *col as u64, *op as u64]);
            tape(rhs, t, s, indices)
        }
    }
}
