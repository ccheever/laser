use super::*;
impl Tape {
    fn value(&mut self, v: &ScalarValue) -> k::SwValue {
        let i = self.words.len();
        self.val(v);
        k::SwValue {
            k: self.words[i] as _,
            x: self.words[i + 1],
        }
    }
}
impl PartialEq for ScalarValue {
    fn eq(&self, v: &Self) -> bool {
        let mut t = Tape::default();
        let a = t.value(self);
        let b = t.value(v);
        k::sw_value_equal(&t.data, a, b).unwrap()
    }
}
impl ScalarValue {
    pub fn kind(&self) -> ScalarKind {
        ScalarKind::from_tag(Tape::default().value(self).k as _).unwrap()
    }
    pub fn as_number(&self) -> f64 {
        k::sw_number(Tape::default().value(self)).unwrap()
    }
    pub fn as_bool(&self) -> bool {
        k::sw_truth(Tape::default().value(self)).unwrap()
    }
    pub fn to_display(&self) -> String {
        let mut t = Tape::default();
        let x = t.value(self);
        let mut b = vec![0; t.data.len() + 512];
        let a = k::sw_show(&t.data, x, &mut b).unwrap();
        string(&finish(b, a).unwrap())
    }
}
pub fn validate_expr(
    expr: &FormulaExpr,
    cells: usize,
    calcs: usize,
    tables: &[StaticTable],
    series: bool,
    depth: usize,
    scans: &mut usize,
) -> Res<()> {
    let mut d = Tape::default();
    d.defs(&[], tables, &[], &[]);
    let mut t = Tape::default();
    t.expr(expr);
    let a = k::sw_check_expr(
        &d.words,
        &t.words,
        cells as _,
        calcs as _,
        depth as _,
        *scans as _,
        series,
    )
    .unwrap();
    *scans = a.p as _;
    ok(a.err)
}
#[derive(Clone, Debug)]
pub struct WidgetCellGraph {
    pub cells: Vec<CellDef>,
    pub tables: Vec<StaticTable>,
    pub calcs: Vec<CalcDef>,
    pub series: Vec<SeriesDef>,
    pub last_turn_ops: usize,
    s: WidgetGraphMutableState,
}
#[derive(Clone, Debug, Default)]
pub struct WidgetGraphMutableState {
    info: k::SwTurn,
    w: Vec<u64>,
    b: Vec<u8>,
    values: Vec<ScalarValue>,
    calc: Vec<ScalarValue>,
    points: Vec<Vec<SeriesPoint>>,
}
impl PartialEq for WidgetGraphMutableState {
    fn eq(&self, b: &Self) -> bool {
        self.values == b.values
            && self.calc == b.calc
            && self.points == b.points
            && self.w.first() == b.w.first()
    }
}
impl WidgetGraphMutableState {
    pub fn cell_values(&self) -> &[ScalarValue] {
        &self.values
    }
    fn copy_state(&self) -> Self {
        let mut w = vec![0; self.w.len()];
        let mut b = vec![0; self.b.len()];
        let info = k::sw_snapshot(self.info, &self.w, &self.b, &mut w, &mut b).unwrap();
        ok(info.err).unwrap();
        Self {
            info,
            w,
            b,
            values: self.values.clone(),
            calc: self.calc.clone(),
            points: self.points.clone(),
        }
    }
}
impl Default for WidgetCellGraph {
    fn default() -> Self {
        Self::build(vec![], vec![], vec![], vec![]).unwrap()
    }
}
impl WidgetCellGraph {
    fn defs(&self) -> Tape {
        let mut d = Tape::default();
        d.defs(&self.cells, &self.tables, &self.calcs, &self.series);
        d
    }
    fn run(&self, op: u32, index: u16, t: Tape) -> Res<WidgetGraphMutableState> {
        let d = self.defs();
        let mut s = self.s.copy_state();
        s.w.resize(680, 0);
        let n = d.data.len() + t.data.len() + s.b.len() + 1_200_000;
        s.b.resize(n, 0);
        let mut mem = vec![0; n];
        s.info = k::sw_turn(
            op,
            index.into(),
            &d.data,
            &d.words,
            &t.data,
            &t.words,
            s.info,
            &mut s.w,
            &mut s.b,
            &mut mem,
        )
        .unwrap();
        ok(s.info.err)?;
        s.w.truncate(s.info.words as _);
        s.b.truncate(s.info.bytes as _);
        let mut r = Read::new(&s.b, &s.w[1..]);
        if op == 21 {
            s.values = vec![r.val()]
        } else {
            s.values = self.cells.iter().map(|_| r.val()).collect();
            s.calc = self.calcs.iter().map(|_| r.val()).collect();
            s.points = self
                .series
                .iter()
                .map(|_| r.list(|r| SeriesPoint { x: r.x(), y: r.x() }))
                .collect()
        }
        Ok(s)
    }
    fn publish(&mut self, op: u32, index: u16, t: Tape) -> Res<bool> {
        self.s = self.run(op, index, t)?;
        self.last_turn_ops = self.s.w[0] as _;
        Ok(self.s.info.changed)
    }
    pub fn build(
        cells: Vec<CellDef>,
        tables: Vec<StaticTable>,
        calcs: Vec<CalcDef>,
        series: Vec<SeriesDef>,
    ) -> Res<Self> {
        let mut g = Self {
            cells,
            tables,
            calcs,
            series,
            last_turn_ops: 0,
            s: WidgetGraphMutableState::default(),
        };
        g.publish(17, 0, Tape::default())?;
        Ok(g)
    }
    pub fn cell_values(&self) -> &[ScalarValue] {
        self.s.cell_values()
    }
    pub fn cell_value(&self, i: u16) -> Option<&ScalarValue> {
        self.s.values.get(i as usize)
    }
    pub fn calc_value(&self, i: u16) -> Option<&ScalarValue> {
        self.s.calc.get(i as usize)
    }
    pub fn series_points(&self, i: u16) -> Option<&[SeriesPoint]> {
        self.s.points.get(i as usize).map(Vec::as_slice)
    }
    pub fn series_name(&self, i: u16) -> Option<&str> {
        self.series.get(i as usize).map(|s| s.name.as_str())
    }
    pub fn snapshot_mutable_state(&self) -> WidgetGraphMutableState {
        self.s.copy_state()
    }
    pub fn restore_mutable_state(&mut self, s: WidgetGraphMutableState) {
        self.s = s.copy_state();
        self.last_turn_ops = self.s.w.first().copied().unwrap_or_default() as _
    }
    pub fn snapshot(&self) -> Vec<(String, ScalarValue)> {
        let d = self.defs();
        let mut pairs = [0; 97];
        let a = k::sw_saved(&d.words, &self.s.w, &mut pairs).unwrap();
        (0..a.p as usize)
            .map(|i| {
                (
                    string(span(&d.data, pairs[1 + 3 * i])),
                    Read::new(&self.s.b, &pairs[2 + 3 * i..]).val(),
                )
            })
            .collect()
    }
    pub fn migrate_from(&mut self, saved: &[(String, ScalarValue)]) -> Res<()> {
        let mut t = Tape::default();
        t.count(saved.len());
        for (n, v) in saved {
            t.text(n);
            t.val(v)
        }
        self.publish(20, 0, t).map(drop)
    }
    pub fn set_cell(&mut self, i: u16, v: ScalarValue) -> Res<bool> {
        let mut t = Tape::default();
        t.val(&v);
        self.publish(19, i, t)
    }
    pub fn apply_assignments(&mut self, ops: &[AssignOp]) -> Res<()> {
        let mut t = Tape::default();
        t.ops(ops);
        self.publish(18, 0, t).map(drop)
    }
    pub fn eval(&self, e: &FormulaExpr) -> Res<ScalarValue> {
        let mut t = Tape::default();
        t.expr(e);
        Ok(self.run(21, 0, t)?.values.remove(0))
    }
    pub fn recompute(&mut self) -> Res<()> {
        self.publish(22, 0, Tape::default()).map(drop)
    }
}
