// A scalar call borrows the two endpoints and four point slots. The native
// entry returns a value, so the adapter only publishes completed calls.
use group_bridge as k;
fn vec(v: V) -> k::GMV3 {
    k::GMV3 {
        x: v.x,
        y: v.y,
        z: v.z,
    }
}
fn rv(v: k::GMV3) -> V {
    V::new(v.x, v.y, v.z)
}
fn vel(v: V, spin: V) -> k::P3BodyVel {
    k::P3BodyVel {
        v: vec(v),
        spin: vec(spin),
    }
}
fn end(b: &Body) -> k::P3RowEnd {
    let [xx, yy, zz, xy, xz, yz] = b.inertia;
    let q = b.rot;
    k::P3RowEnd {
        p: vec(b.p),
        q: k::GMQuat {
            x: q.x,
            y: q.y,
            z: q.z,
            w: q.w,
        },
        mass: b.mass.inv_mass,
        inertia: k::P3Sym {
            xx,
            yy,
            zz,
            xy,
            xz,
            yz,
        },
        vel: vel(b.v, b.spin),
    }
}
fn put(b: &mut Body, v: k::P3BodyVel) {
    b.v = rv(v.v);
    b.spin = rv(v.spin);
}

pub(crate) fn disk([x, y]: [f32; 2], limit: f32) -> [f32; 2] {
    let d = k::p3_row_disk(k::GMV2 { x, y }, limit).unwrap();
    [d.x, d.y]
}
pub(crate) fn rel_vel(va: V, sa: V, vz: V, sz: V, [ra, rb]: [V; 2]) -> V {
    rv(k::p3_row_relative(&vel(va, sa), &vel(vz, sz), vec(ra), vec(rb)).unwrap())
}
pub(crate) fn relative(a: &Body, b: &Body, arms: [V; 2]) -> V {
    rel_vel(a.v, a.spin, b.v, b.spin, arms)
}
pub(crate) fn effective(a: &Body, b: &Body, [ra, rb]: [V; 2], m: V, n: V) -> f32 {
    k::p3_row_effective(&end(a), &end(b), vec(ra), vec(rb), vec(m), vec(n)).unwrap()
}
pub(crate) fn capture_point(
    vn: f32,
    raw: f32,
    swept_rest: bool,
    h: f32,
    threshold: f32,
    closing_gap: &mut bool,
    approach: &mut f32,
    responded: &mut bool,
) -> bool {
    let state =
        k::p3_row_capture_point(vn, raw, swept_rest, h, threshold, *approach, *responded).unwrap();
    *closing_gap = state.closing;
    *approach = state.approach;
    *responded = state.responded;
    state.bounces
}
pub(crate) fn bounce_point(
    ba: &Body,
    bz: &Body,
    va: &mut BodyVel,
    vz: &mut BodyVel,
    [a, b]: [V; 2],
    n: V,
    rest: f32,
    approach: f32,
    kn: f32,
    gap: f32,
) -> bool {
    let mut input = k::P3RowWork {
        a: end(ba),
        b: end(bz),
        n: vec(n),
        ..Default::default()
    };
    input.a.vel = vel(va.v, va.spin);
    input.b.vel = vel(vz.v, vz.spin);
    input.p0 = k::P3RowSlot {
        a: vec(a),
        b: vec(b),
        kn,
        gap,
        ..Default::default()
    };
    input.p0.state.approach = approach;
    let p = k::p3_row_impacts(&input, rest).unwrap();
    *va = BodyVel {
        v: rv(p.a.v),
        spin: rv(p.a.spin),
    };
    *vz = BodyVel {
        v: rv(p.b.v),
        spin: rv(p.b.spin),
    };
    p.applied
}

fn point(p: &Point) -> k::P3RowSlot {
    let [x, y, z] = p.kt;
    k::P3RowSlot {
        a: vec(p.arms[0]),
        b: vec(p.arms[1]),
        na: vec(p.wn[0]),
        nb: vec(p.wn[1]),
        ta: vec(p.wt[0][0]),
        tb: vec(p.wt[0][1]),
        ua: vec(p.wt[1][0]),
        ub: vec(p.wt[1][1]),
        kn: p.kn,
        kt: k::GMV3 { x, y, z },
        gap: p.gap,
        state: k::P3RowState {
            closing: p.closing_gap,
            approach: p.approach,
            responded: p.responded,
            bounces: false,
        },
        ..Default::default()
    }
}
fn slots(z: &k::P3RowWork) -> [k::P3RowSlot; 4] {
    [z.p0, z.p1, z.p2, z.p3]
}
fn write_points(rp: &mut RowPoints, z: &k::P3RowWork) {
    rp.support_slop = z.slop;
    rp.order = z.order.to_le_bytes();
    rp.coupling = [z.coupling.x, z.coupling.y];
    rp.points = slots(z).map(|p| Point {
        arms: [rv(p.a), rv(p.b)],
        wn: [rv(p.na), rv(p.nb)],
        wt: [[rv(p.ta), rv(p.tb)], [rv(p.ua), rv(p.ub)]],
        kt: [p.kt.x, p.kt.y, p.kt.z],
        kn: p.kn,
        gap: p.gap,
        closing_gap: p.state.closing,
        approach: p.state.approach,
        responded: p.state.responded,
    });
}
fn limits(c: PhysicsConfig, h: f32) -> k::P3RowLimit {
    k::P3RowLimit {
        h,
        threshold: c.restitution_threshold,
        cap: c.max_push_out_speed,
        slop: c.slop,
    }
}
impl Row {
    fn access(&self, op: u32, len: usize) -> bool {
        let [a, b] = self.ids;
        match k::p3_row_access(
            op,
            self.joint.is_some(),
            self.coeff.map_or(0., |s| s.bias_rate),
            a as u64,
            b as u64,
            len as u64,
        )
        .unwrap()
        {
            0 => true,
            1 => false,
            2 => std::panic::panic_any(String::from("distinct endpoints: IndexOutOfBounds")),
            _ => std::panic::panic_any(String::from("distinct endpoints: OverlappingIndices")),
        }
    }
    fn header(&self) -> k::P3Row {
        let coeff = self
            .coeff
            .map(|s| k::PcSoftCoeffs {
                mass_scale: s.mass_scale,
                impulse_scale: s.impulse_scale,
                bias_rate: s.bias_rate,
            })
            .unwrap_or_default();
        k::P3Row {
            has_joint: self.joint.is_some(),
            n: vec(self.n),
            mu: self.mu,
            depth: self.depth,
            thin: self.thin,
            restitution: self.restitution,
            rest: self.rest,
            has_coeff: self.coeff.is_some(),
            coeff,
            swept: self.swept,
            count: self.count.try_into().unwrap(),
            basis: k::P3Basis {
                first: vec(self.basis[0]),
                second: vec(self.basis[1]),
            },
            ..Default::default()
        }
    }
    fn input(&self, rp: &RowPoints, b: Option<&[Body]>) -> k::P3RowWork {
        let [a, b] = b.map(|v| self.ids.map(|i| end(&v[i]))).unwrap_or_default();
        let [p0, p1, p2, p3] = [0, 1, 2, 3].map(|i| {
            let [x, y] = self.t[i];
            k::P3RowSlot {
                la: vec(self.anchors[0][i]),
                lb: vec(self.anchors[1][i]),
                j: self.j[i],
                t: k::GMV2 { x, y },
                ..point(&rp.points[i])
            }
        });
        let [x, y] = rp.coupling;
        k::P3RowWork {
            a,
            b,
            p0,
            p1,
            p2,
            p3,
            n: vec(self.n),
            order: u32::from_le_bytes(rp.order),
            coupling: k::GMV2 { x, y },
            slop: rp.support_slop,
            ..Default::default()
        }
    }
    fn write(&mut self, b: &mut [Body], w: &k::P3RowWork) {
        for (i, p) in slots(w).iter().enumerate() {
            self.j[i] = p.j;
            self.t[i] = [p.t.x, p.t.y];
        }
        put(&mut b[self.ids[0]], w.a.vel);
        put(&mut b[self.ids[1]], w.b.vel);
    }
    pub(crate) fn bears_load(&self, rp: &RowPoints) -> bool {
        k::p3_row_loaded(&self.header(), &self.input(rp, None)).unwrap()
    }
    pub fn width(&self) -> u64 {
        k::p3_row_width(&self.header()).unwrap()
    }
    pub(super) fn support_gap(rp: &RowPoints, i: usize) -> f32 {
        k::p3_row_gap(&point(&rp.points[i]), rp.support_slop).unwrap()
    }
    pub(super) fn prepare(&self, rp: &mut RowPoints) {
        let w =
            k::p3_row_apply(&self.header(), &self.input(rp, None), Default::default(), 0).unwrap();
        write_points(rp, &w);
    }
    pub(super) fn refresh(&mut self, rp: &mut RowPoints, b: &[Body], slop: f32) {
        let c = k::P3RowLimit {
            slop,
            ..Default::default()
        };
        let w = k::p3_row_apply(&self.header(), &self.input(rp, Some(b)), c, 1).unwrap();
        self.n = rv(w.n);
        write_points(rp, &w);
    }
    pub(super) fn relax_refresh(&mut self, rp: &mut RowPoints, b: &[Body]) {
        let w = k::p3_row_apply(
            &self.header(),
            &self.input(rp, Some(b)),
            Default::default(),
            2,
        )
        .unwrap();
        self.n = rv(w.n);
        write_points(rp, &w);
    }
    pub(super) fn capture(&self, rp: &mut RowPoints, b: &[Body], h: f32, threshold: f32) {
        let c = k::P3RowLimit {
            h,
            threshold,
            ..Default::default()
        };
        let w = k::p3_row_apply(&self.header(), &self.input(rp, Some(b)), c, 3).unwrap();
        write_points(rp, &w);
    }
    pub(super) fn warm(&mut self, rp: &RowPoints, b: &mut [Body]) {
        if !self.access(4, b.len()) {
            return;
        }
        let w = k::p3_row_apply(
            &self.header(),
            &self.input(rp, Some(b)),
            Default::default(),
            4,
        )
        .unwrap();
        self.write(b, &w);
    }
    pub(super) fn solve_inner(
        &mut self,
        rp: &mut RowPoints,
        b: &mut [Body],
        c: PhysicsConfig,
        h: f32,
        relax: bool,
    ) -> u64 {
        if !self.access(if relax { 6 } else { 5 }, b.len()) {
            return 0;
        }
        let w = k::p3_row_apply(
            &self.header(),
            &self.input(rp, Some(b)),
            limits(c, h),
            if relax { 6 } else { 5 },
        )
        .unwrap();
        write_points(rp, &w);
        self.write(b, &w);
        w.visits
    }
    pub(super) fn bounce(&self, rp: &mut RowPoints, b: &mut [Body], c: PhysicsConfig) {
        if !self.access(7, b.len()) {
            return;
        }
        let w =
            k::p3_row_apply(&self.header(), &self.input(rp, Some(b)), limits(c, 0.), 7).unwrap();
        write_points(rp, &w);
        put(&mut b[self.ids[0]], w.a.vel);
        put(&mut b[self.ids[1]], w.b.vel);
    }
}
impl Roll {
    pub(super) fn resist(&mut self, row: &Row, b: &mut [Body]) {
        if !row.access(8, b.len()) {
            return;
        }
        let mut input = row.input(&RowPoints::default(), Some(b));
        input.roll = k::P3Roll {
            arm: self.arm,
            spent: vec(self.spent),
        };
        let w = k::p3_row_apply(&row.header(), &input, Default::default(), 8).unwrap();
        self.spent = rv(w.roll.spent);
        put(&mut b[row.ids[0]], w.a.vel);
        put(&mut b[row.ids[1]], w.b.vel);
    }
}
