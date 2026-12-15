// Materialize typed K output fields as Rust values. Never parse wire bytes.
use super::*;
pub struct Read<'a>(&'a [u8], std::slice::Iter<'a, u64>);
impl<'a> Read<'a> {
    pub fn new(b: &'a [u8], w: &'a [u64]) -> Self {
        Self(b, w.iter())
    }
    pub fn u(&mut self) -> u64 {
        *self.1.next().unwrap()
    }
    pub fn f(&mut self) -> f32 {
        f32::from_bits(self.u() as _)
    }
    pub fn x(&mut self) -> f64 {
        f64::from_bits(self.u())
    }
    fn bytes(&mut self) -> Vec<u8> {
        span(self.0, self.u()).to_owned()
    }
    pub fn text(&mut self) -> String {
        string(&self.bytes())
    }
    pub fn list<T>(&mut self, mut get: impl FnMut(&mut Self) -> T) -> Vec<T> {
        (0..self.u()).map(|_| get(self)).collect()
    }
    pub fn val(&mut self) -> ScalarValue {
        match self.u() {
            0 => ScalarValue::Number(self.x()),
            1 => ScalarValue::Bool(self.u() != 0),
            2 => ScalarValue::Str(self.text()),
            _ => unreachable!(),
        }
    }
    fn boxed(&mut self) -> Box<FormulaExpr> {
        Box::new(self.expr())
    }
    fn expr(&mut self) -> FormulaExpr {
        use FormulaExpr::*;
        match self.u() {
            0 => Lit(self.val()),
            1 => Cell(self.u() as _),
            2 => Calc(self.u() as _),
            3 => LoopVar,
            4 => Unary(UnaryOp::from_tag(self.u() as _).unwrap(), self.boxed()),
            5 => Binary(
                BinaryOp::from_tag(self.u() as _).unwrap(),
                self.boxed(),
                self.boxed(),
            ),
            6 => Ternary(self.boxed(), self.boxed(), self.boxed()),
            7 => Math(
                MathFn::from_tag(self.u() as _).unwrap(),
                self.list(Self::expr),
            ),
            8 => {
                let f = NumFmt::from_tag(self.u() as _).unwrap();
                Format(self.boxed(), f)
            }
            9 => Interp(self.list(|r| {
                if r.u() == 0 {
                    InterpPart::Literal(r.text())
                } else {
                    InterpPart::Expr(r.expr())
                }
            })),
            10 => TableLookup {
                table: self.u() as _,
                col: self.u() as _,
                row_idx: self.boxed(),
            },
            11 => TableCount {
                table: self.u() as _,
                col: self.u() as _,
                op: BinaryOp::from_tag(self.u() as _).unwrap(),
                rhs: self.boxed(),
            },
            _ => unreachable!(),
        }
    }
    fn attr(&mut self) -> NodeAttr {
        use NodeAttr::*;
        match self.u() {
            0 => TextSink {
                sink: self.u() as _,
                expr: self.expr(),
            },
            1 => NumericProp {
                prop: self.u() as _,
                value: self.x(),
            },
            2 => BindingCell(self.u() as _),
            3 => FormatHint(NumFmt::from_tag(self.u() as _).unwrap()),
            4 => ChartSpec {
                mark: self.u() as _,
                series_idx: self.u() as _,
            },
            5 => EachTable(self.u() as _),
            6 => Visibility(self.expr()),
            7 => IslandRef {
                component_id: self.text(),
                slot_name: self.text(),
                fallback_node: Some(self.u() as u16).filter(|x| *x != u16::MAX),
            },
            8 => ForbiddenStringSink(self.text()),
            9 => MathAst(self.bytes()),
            10 => DiagramSpec(self.bytes()),
            11 => VectorScene(self.bytes()),
            _ => unreachable!(),
        }
    }
    fn node(&mut self) -> WireNode {
        WireNode {
            parent: self.u() as _,
            kind: NodeKind::from_tag(self.u() as _).unwrap(),
            template_id: self.u() as _,
            style_rule: self.u() as _,
            attrs: self.list(Self::attr),
            action: match self.u() {
                0 => NodeAction::None,
                1 => NodeAction::Local {
                    assignments: self.list(|r| AssignOp {
                        target_cell: r.u() as _,
                        expr: r.expr(),
                    }),
                    emit: (self.u() != 0)
                        .then(|| (self.text(), self.list(|r| (r.text(), r.expr())))),
                },
                2 => NodeAction::ServerAction {
                    action_name: self.text(),
                    envelope_digest: self.u(),
                },
                _ => unreachable!(),
            },
        }
    }
    pub fn frame(&mut self) -> Frame {
        use Frame::*;
        match self.u() {
            1 => Init {
                id: self.text(),
                title: self.text(),
                envelope_digest: self.u(),
            },
            2 => Skeleton {
                skeleton_id: self.u(),
                version: self.u() as _,
                cells: self.list(|r| CellDef {
                    name: r.text(),
                    init: r.val(),
                }),
                tables: self.list(|r| StaticTable {
                    name: r.text(),
                    cols: r.list(Self::text),
                    rows: r.list(|r| r.list(Self::val)),
                }),
                calcs: self.list(|r| CalcDef {
                    name: r.text(),
                    expr: r.expr(),
                }),
                series: self.list(|r| SeriesDef {
                    name: r.text(),
                    from: r.expr(),
                    to: r.expr(),
                    max_points: r.u() as _,
                    x_expr: r.expr(),
                    y_expr: r.expr(),
                }),
                nodes: self.list(Self::node),
                style_ir: self.bytes(),
            },
            3 => SlotDelta {
                skeleton_id: self.u(),
                seq: self.u(),
                patches: self.list(|r| (r.u() as _, r.val())),
            },
            4 => AppendNode(self.node()),
            5 => AppendRow {
                table_idx: self.u() as _,
                values: self.list(Self::val),
            },
            6 => WidgetEvent {
                action: self.text(),
                payload_json: self.text(),
            },
            7 => Done {
                skeleton_id: self.u(),
            },
            _ => unreachable!(),
        }
    }
}
