// Lossless representation conversion only. Scalar fields occupy one word,
// strings and blobs contain a byte offset and length in the same word.
use super::*;

#[derive(Default, Clone)]
pub struct Tape {
    pub data: Vec<u8>,
    pub words: Vec<u64>,
}

impl Tape {
    pub fn put(&mut self, n: impl Into<u64>) {
        self.words.push(n.into());
    }
    pub fn count(&mut self, n: usize) {
        self.put(n as u64)
    }
    pub fn byte(&mut self, n: u8) {
        self.put(n)
    }
    pub fn bytes(&mut self, b: &[u8]) {
        self.put(self.data.len() as u64 | (b.len() as u64) << 32);
        self.data.extend(b)
    }
    pub fn text(&mut self, s: &str) {
        self.bytes(s.as_bytes())
    }
    pub fn val(&mut self, v: &ScalarValue) {
        match v {
            ScalarValue::Number(x) => {
                self.byte(0);
                self.put(x.to_bits())
            }
            ScalarValue::Bool(x) => {
                self.byte(1);
                self.put(*x)
            }
            ScalarValue::Str(x) => {
                self.byte(2);
                self.text(x)
            }
        }
    }
    pub fn expr(&mut self, e: &FormulaExpr) {
        use FormulaExpr::*;
        match e {
            Lit(v) => {
                self.byte(0);
                self.val(v)
            }
            Cell(i) => {
                self.byte(1);
                self.put(*i)
            }
            Calc(i) => {
                self.byte(2);
                self.put(*i)
            }
            LoopVar => self.byte(3),
            Unary(op, a) => {
                self.byte(4);
                self.byte(*op as u8);
                self.expr(a)
            }
            Binary(op, a, b) => {
                self.byte(5);
                self.byte(*op as u8);
                self.expr(a);
                self.expr(b)
            }
            Ternary(a, b, c) => {
                self.byte(6);
                self.expr(a);
                self.expr(b);
                self.expr(c)
            }
            Math(f, args) => {
                self.byte(7);
                self.byte(*f as u8);
                self.count(args.len());
                for a in args {
                    self.expr(a)
                }
            }
            Format(a, f) => {
                self.byte(8);
                self.byte(*f as u8);
                self.expr(a)
            }
            Interp(parts) => {
                self.byte(9);
                self.count(parts.len());
                for p in parts {
                    match p {
                        InterpPart::Literal(s) => {
                            self.byte(0);
                            self.text(s)
                        }
                        InterpPart::Expr(x) => {
                            self.byte(1);
                            self.expr(x)
                        }
                    }
                }
            }
            TableLookup {
                table,
                row_idx,
                col,
            } => {
                self.byte(10);
                self.put(*table);
                self.put(*col);
                self.expr(row_idx)
            }
            TableCount {
                table,
                col,
                op,
                rhs,
            } => {
                self.byte(11);
                self.put(*table);
                self.put(*col);
                self.byte(*op as u8);
                self.expr(rhs)
            }
        }
    }
    pub fn defs(
        &mut self,
        cells: &[CellDef],
        tables: &[StaticTable],
        calcs: &[CalcDef],
        series: &[SeriesDef],
    ) {
        self.count(cells.len());
        for c in cells {
            self.text(&c.name);
            self.val(&c.init)
        }
        self.count(tables.len());
        for t in tables {
            self.text(&t.name);
            self.count(t.cols.len());
            for c in &t.cols {
                self.text(c)
            }
            self.count(t.rows.len());
            for r in &t.rows {
                self.count(r.len());
                for v in r {
                    self.val(v)
                }
            }
        }
        self.count(calcs.len());
        for c in calcs {
            self.text(&c.name);
            self.expr(&c.expr)
        }
        self.count(series.len());
        for s in series {
            self.text(&s.name);
            self.expr(&s.from);
            self.expr(&s.to);
            self.put(s.max_points);
            self.expr(&s.x_expr);
            self.expr(&s.y_expr)
        }
    }
    pub fn ops(&mut self, ops: &[AssignOp]) {
        self.count(ops.len());
        for a in ops {
            self.put(a.target_cell);
            self.expr(&a.expr)
        }
    }
    pub fn node(&mut self, n: &WireNode) {
        self.put(n.parent);
        self.byte(n.kind as u8);
        self.put(n.template_id);
        self.put(n.style_rule);
        self.count(n.attrs.len());
        for a in &n.attrs {
            use NodeAttr::*;
            match a {
                TextSink { sink, expr } => {
                    self.byte(0);
                    self.byte(*sink);
                    self.expr(expr)
                }
                NumericProp { prop, value } => {
                    self.byte(1);
                    self.byte(*prop);
                    self.put(value.to_bits())
                }
                BindingCell(c) => {
                    self.byte(2);
                    self.put(*c)
                }
                FormatHint(f) => {
                    self.byte(3);
                    self.byte(*f as u8)
                }
                ChartSpec { mark, series_idx } => {
                    self.byte(4);
                    self.byte(*mark);
                    self.put(*series_idx)
                }
                EachTable(t) => {
                    self.byte(5);
                    self.put(*t)
                }
                Visibility(e) => {
                    self.byte(6);
                    self.expr(e)
                }
                IslandRef {
                    component_id,
                    slot_name,
                    fallback_node,
                } => {
                    self.byte(7);
                    self.text(component_id);
                    self.text(slot_name);
                    self.put(fallback_node.unwrap_or(u16::MAX))
                }
                ForbiddenStringSink(s) => {
                    self.byte(8);
                    self.text(s)
                }
                MathAst(b) => {
                    self.byte(9);
                    self.bytes(b)
                }
                DiagramSpec(b) => {
                    self.byte(10);
                    self.bytes(b)
                }
                VectorScene(b) => {
                    self.byte(11);
                    self.bytes(b)
                }
            }
        }
        match &n.action {
            NodeAction::None => self.byte(0),
            NodeAction::Local { assignments, emit } => {
                self.byte(1);
                self.ops(assignments);
                self.put(emit.is_some());
                if let Some((name, f)) = emit {
                    self.text(name);
                    self.count(f.len());
                    for (k, v) in f {
                        self.text(k);
                        self.expr(v)
                    }
                }
            }
            NodeAction::ServerAction {
                action_name,
                envelope_digest,
            } => {
                self.byte(2);
                self.text(action_name);
                self.put(*envelope_digest)
            }
        }
    }
    pub fn frame(&mut self, f: &Frame) {
        use Frame::*;
        match f {
            Init {
                id,
                title,
                envelope_digest,
            } => {
                self.byte(1);
                self.text(id);
                self.text(title);
                self.put(*envelope_digest)
            }
            Skeleton {
                skeleton_id,
                version,
                cells,
                tables,
                calcs,
                series,
                nodes,
                style_ir,
            } => {
                self.byte(2);
                self.put(*skeleton_id);
                self.put(*version);
                self.defs(cells, tables, calcs, series);
                self.count(nodes.len());
                for n in nodes {
                    self.node(n)
                }
                self.bytes(style_ir)
            }
            SlotDelta {
                skeleton_id,
                seq,
                patches,
            } => {
                self.byte(3);
                self.put(*skeleton_id);
                self.put(*seq);
                self.count(patches.len());
                for (i, v) in patches {
                    self.put(*i);
                    self.val(v)
                }
            }
            AppendNode(n) => {
                self.byte(4);
                self.node(n)
            }
            AppendRow { table_idx, values } => {
                self.byte(5);
                self.put(*table_idx);
                self.count(values.len());
                for v in values {
                    self.val(v)
                }
            }
            WidgetEvent {
                action,
                payload_json,
            } => {
                self.byte(6);
                self.text(action);
                self.text(payload_json)
            }
            Done { skeleton_id } => {
                self.byte(7);
                self.put(*skeleton_id)
            }
        }
    }
}
