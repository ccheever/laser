use exact_plan::{Code, Plan};
pub fn word(n: usize) -> u32 {
    n.try_into().unwrap()
}

#[derive(Default)]
pub struct Wire(pub Vec<u8>);
impl Wire {
    pub fn words(&mut self, data: &[u32]) {
        for x in data {
            self.0.extend(x.to_le_bytes());
        }
    }
    pub fn blob(&mut self, s: &[u8]) -> u32 {
        let p = word(self.0.len());
        self.words(&[word(s.len())]);
        self.0.extend(s);
        p
    }
    fn start(&mut self, table: usize, n: usize) {
        let at = word(self.0.len());
        self.0[table * 8..table * 8 + 4].copy_from_slice(&at.to_le_bytes());
        self.0[table * 8 + 4..table * 8 + 8].copy_from_slice(&word(n).to_le_bytes());
    }
    fn bodies(&mut self, t: usize, units: &[Code]) {
        self.start(t, units.len());
        for c in units {
            self.words(&[c.offset, c.len]);
        }
    }
}
pub fn plan(p: &Plan, units: &[Code]) -> Vec<u8> {
    tables(p, units, false)
}
pub fn wake(p: &Plan) -> Vec<u8> {
    tables(p, &[], true)
}
fn tables(p: &Plan, units: &[Code], wake: bool) -> Vec<u8> {
    let mut w = Wire(vec![0; if wake { 25 * 8 } else { 20 * 8 }]);
    let offsets: Vec<_> = p.strings.iter().map(|s| w.blob(s.as_bytes())).collect();
    w.start(0, offsets.len());
    w.words(&offsets);
    w.start(1, p.code.len());
    w.0.extend_from_slice(&p.code);
    w.start(2, p.bindings.len());
    for r in p.bindings.iter() {
        w.words(&[r.kind as u32, r.id.into(), r.expr.offset, r.expr.len]);
    }
    w.start(3, p.nodes.len());
    for n in p.nodes.iter() {
        w.words(&[
            n.node_type.into(),
            n.parent.map_or(u32::MAX, |p| p.0),
            n.arm.map_or(u32::MAX, |a| a.0),
            n.bindings.start,
            n.bindings.len,
            n.handlers.start,
            n.handlers.len,
        ]);
    }
    w.start(4, p.arms.len());
    for a in &p.arms {
        w.words(&[a.region.0]);
    }
    w.start(5, p.regions.len());
    for r in &p.regions {
        w.words(&[
            r.parent.map_or(u32::MAX, |p| p.0),
            r.arm.map_or(u32::MAX, |a| a.0),
        ]);
    }
    w.start(6, p.derives.len());
    for r in &p.derives {
        w.words(&[r.body.offset, r.body.len, r.unsettled.into()]);
    }
    w.start(7, p.handlers.len());
    for r in &p.handlers {
        w.words(&[r.event as u32]);
    }
    w.start(8, p.resources.len());
    for r in &p.resources {
        w.words(&[r.source.0, r.reader.into(), r.keep.into()]);
    }
    w.start(9, p.tools.len());
    for r in &p.tools {
        w.words(&[r.face.0]);
    }
    w.start(10, p.sequences.len());
    for r in &p.sequences {
        w.words(&[
            r.clock_out.offset,
            r.clock_out.len,
            r.clock.offset,
            r.clock.len,
        ]);
    }
    w.start(11, 6);
    w.words(&[
        word(p.keyframes.len()),
        p.router.is_some().into(),
        word(p.fetches.len()),
        word(p.surfaces.len()),
        word(p.sounds.len()),
        p.format.is_some().into(),
    ]);
    let mut bodies = vec![];
    p.each_code(&mut |c| bodies.push(c));
    w.bodies(12, &bodies);
    w.bodies(13, units);
    w.start(14, p.axes.len());
    for a in &p.axes {
        w.words(&[a.name.0, a.values.0]);
    }
    w.start(15, p.theme.len());
    for r in &p.theme {
        w.words(&[
            r.name.0,
            r.role.0,
            r.value.0,
            r.kind.into(),
            r.slices.start,
            r.slices.len,
        ]);
    }
    w.start(16, p.theme_slices.len());
    for r in &p.theme_slices {
        w.words(&[r.value.0]);
    }
    w.start(17, p.keyframes.len());
    for r in &p.keyframes {
        w.words(&[r.name.0, r.css.0]);
    }
    w.start(18, p.icons.len());
    for r in &p.icons {
        w.words(&icon_of(r));
    }
    w.start(19, p.stacks.len());
    for r in &p.stacks {
        w.words(&[r.members.len]);
        for id in r.members.iter() {
            let m = p.stack_member(id);
            w.words(&[m.family.is_some().into()]);
            let name = m
                .family
                .map_or_else(|| m.kind.name(), |f| p.str(p.familie(f).name));
            w.blob(name.as_bytes());
        }
    }
    if wake {
        w.start(20, p.resources.len());
        for r in &p.resources {
            let ty = p.type_(r.ty);
            w.words(&[ty.kind as u32, ty.fields.start, ty.fields.len]);
        }
        w.start(21, p.fields.len());
        for row in &p.fields {
            w.words(&[row.name.0]);
        }
        w.start(22, p.actions.len());
        for row in &p.actions {
            w.words(&[row.body.offset, row.body.len]);
        }
        w.start(23, p.handlers.len());
        for row in &p.handlers {
            w.words(&[row.action.0, row.args.start, row.args.len]);
        }
        w.start(24, p.args.len());
        for row in &p.args {
            w.words(&[row.expr.offset, row.expr.len]);
        }
    }
    w.0
}
impl Wire {
    pub fn value(&mut self, v: &exact_plan::Value) -> u32 {
        use exact_plan::Value;
        let pos = word(self.0.len());
        match v {
            Value::Record(r) | Value::List(r) => {
                self.words(&[
                    if matches!(v, Value::List(_)) { 3 } else { 4 },
                    word(r.len()),
                ]);
                let start = self.0.len();
                self.0.resize(start + 4 * r.len(), 0);
                for (i, c) in r.iter().enumerate() {
                    let a = self.value(c);
                    self.0[start + i * 4..start + i * 4 + 4].copy_from_slice(&a.to_le_bytes());
                }
            }
            Value::Number(n) => {
                self.words(&[2]);
                self.0.extend(n.to_le_bytes());
            }
            Value::Bool(v) => self.words(&[5, (*v).into()]),
            Value::Option(v) => {
                self.words(&[6, v.is_some().into()]);
                if let Some(x) = v {
                    self.value(x);
                }
            }
            _ => {
                if let Some(t) = v.as_str() {
                    self.words(&[1]);
                    self.blob(t.as_bytes());
                } else {
                    self.words(&[0]);
                }
            }
        }
        pos
    }
    pub fn decoration(&mut self, r: &exact_kernel_style::decorations::Decorations) {
        self.blob(r.value.as_bytes());
        for x in &r.spans {
            self.blob(x.name.as_bytes());
            self.words(&[x.range.start, x.range.end]);
        }
    }
}
pub fn icon_of(r: &exact_plan::IconsRow) -> [u32; 5] {
    [
        r.name.0,
        r.sf.0,
        r.view_box.0,
        r.path.raw_for_icon().0,
        r.svg.0,
    ]
}
