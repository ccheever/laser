fn assign(w: &mut W, i: usize, v: k::GMV3) {
    (w.x.0[i], w.y.0[i], w.z.0[i]) = (v.x, v.y, v.z);
}
fn read(w: W, i: usize) -> k::GMV3 {
    vec(w.lane(i))
}
fn unpacked(p: &k::P3Packed) -> [k::P3PackLane; 4] {
    [p.l0, p.l1, p.l2, p.l3]
}
fn packed(len: usize, [l0, l1, l2, l3]: [k::P3PackLane; 4]) -> k::P3Packed {
    k::P3Packed {
        l0,
        l1,
        l2,
        l3,
        len: len as _,
        ..Default::default()
    }
}
fn body_vel(v: k::P3BodyVel) -> BodyVel {
    BodyVel {
        v: rv(v.v),
        spin: rv(v.spin),
    }
}
fn pair([x, y]: [f32; 2]) -> k::GMV2 {
    k::GMV2 { x, y }
}
fn quat(q: Quat) -> k::GMQuat {
    k::GMQuat {
        x: q.x,
        y: q.y,
        z: q.z,
        w: q.w,
    }
}
pub(crate) fn anchors([a, b, c, d]: [V; 4], centre: V, inverse: Quat) -> [V; 4] {
    let points = k::P3Anchors {
        a: vec(a),
        b: vec(b),
        c: vec(c),
        d: vec(d),
    };
    let v = k::p3_pack_anchors(&points, vec(centre), quat(inverse)).unwrap();
    [v.a, v.b, v.c, v.d].map(rv)
}

impl Pack {
    fn prepared(rows: &[Row], g: &[usize], pts: &[RowPoints], b: &[Body]) -> k::P3Packed {
        let mut lanes = [k::P3PackLane::default(); 4];
        for (i, &index) in g.iter().enumerate() {
            let r = &rows[index];
            let mut row = r.header();
            row.ends = k::P3PartPair {
                i: r.ids[0] as _,
                j: r.ids[1] as _,
            };
            lanes[i] = k::P3PackLane {
                row,
                work: r.input(&pts[i], Some(b)),
                index: index as _,
                ..Default::default()
            };
        }
        packed(g.len(), lanes)
    }
    fn init(&mut self, aux: &mut PackAux, p: &k::P3Packed) {
        self.len = p.len as _;
        self.uniform_order = p.uniform;
        self.common_order = p.l0.work.order.to_le_bytes();
        #[cfg(test)]
        {
            self.whole = [0; 3];
        }
        for (i, lane) in unpacked(p).iter().enumerate() {
            let r = lane.row;
            let w = lane.work;
            let flags = k::p3_pack_masks(lane).unwrap();
            aux.rows[i] = lane.index;
            aux.counts[i] = r.count as _;
            aux.support_slop[i] = w.slop;
            aux.max_arm[i] = [lane.reach.x, lane.reach.y];
            aux.restitution[i] = r.restitution;
            self.slot[i] = lane.slot.to_le_bytes();
            self.order[i] = w.order.to_le_bytes();
            self.ends[0][i] = r.ends.i;
            self.ends[1][i] = r.ends.j;
            self.inverse[0].0[i] = w.a.mass;
            self.inverse[1].0[i] = w.b.mass;
            self.stage[0][i] = flags.stage0;
            self.stage[1][i] = flags.stage1;
            self.same[0][i] = flags.same0;
            self.same[1][i] = flags.same1;
            self.rough[i] = flags.rough;
            self.swept[i] = flags.swept;
            self.mu.0[i] = r.mu;
            self.depth.0[i] = r.depth;
            self.mass_scale.0[i] = r.coeff.mass_scale;
            self.impulse_scale.0[i] = r.coeff.impulse_scale;
            self.bias_rate.0[i] = r.coeff.bias_rate;
            self.coupling[0].0[i] = w.coupling.x;
            self.coupling[1].0[i] = w.coupling.y;
            assign(&mut self.normal, i, w.n);
            assign(&mut self.basis[0], i, r.basis.first);
            assign(&mut self.basis[1], i, r.basis.second);
            let points = slots(&w);
            for s in 0..4 {
                let v = points[self.slot[i][s] as usize];
                let held = &mut self.slots[s];
                held.kn.0[i] = v.kn;
                for (e, (arm, response, anchor)) in [(v.a, v.na, v.la), (v.b, v.nb, v.lb)]
                    .into_iter()
                    .enumerate()
                {
                    assign(&mut held.arms[e], i, arm);
                    assign(&mut held.wn[e], i, response);
                    assign(&mut aux.anchors[s][e], i, anchor);
                }
                self.has[s][i] = [flags.has0, flags.has1, flags.has2, flags.has3][s];
                let f = &mut self.points[s];
                let v = points[s];
                for (j, pair) in [[v.ta, v.tb], [v.ua, v.ub]].into_iter().enumerate() {
                    for e in 0..2 {
                        assign(&mut f.wt[j][e], i, pair[e]);
                    }
                }
                (f.kt[0].0[i], f.kt[1].0[i], f.kt[2].0[i]) = (v.kt.x, v.kt.y, v.kt.z);
            }
        }
        self.publish(p, Some(aux), None);
    }
    pub(super) fn prepare_four(
        &mut self,
        aux: &mut PackAux,
        rows: &[Row],
        g: &[usize],
        pts: &[RowPoints],
        b: &[Body],
        slop: f32,
    ) -> bool {
        let p = k::p3_pack_fill(&Self::prepared(rows, g, pts, b), true, slop).unwrap();
        if p.full {
            self.init(aux, &p);
            #[cfg(test)]
            {
                self.whole[0] += 1;
            }
        }
        p.full
    }
    pub(crate) fn fill(
        &mut self,
        aux: &mut PackAux,
        rows: &[Row],
        g: &[usize],
        pts: &[RowPoints],
        b: &[Body],
    ) {
        let p = k::p3_pack_fill(&Self::prepared(rows, g, pts, b), false, 0.).unwrap();
        self.init(aux, &p);
    }
    fn publish(
        &mut self,
        p: &k::P3Packed,
        mut aux: Option<&mut PackAux>,
        mut vels: Option<&mut [BodyVel]>,
    ) {
        if let Some(a) = aux.as_mut() {
            a.bounced = p.bounced;
            a.may_bounce = p.may_bounce;
            a.has_closing = p.closing;
        }
        for (i, lane) in
            unpacked(p)
                .iter()
                .enumerate()
                .take(if vels.is_some() { p.len as usize } else { 4 })
        {
            let w = lane.work;
            let pts = slots(&w);
            for s in 0..4 {
                let v = pts[self.slot[i][s] as usize];
                self.t[s][0].0[i] = pts[s].t.x;
                self.t[s][1].0[i] = pts[s].t.y;
                self.j[s].0[i] = v.j;
                self.responded[s][i] = u32::from(v.state.responded).wrapping_neg();
                if let Some(a) = aux.as_mut() {
                    self.gap[s].0[i] = k::p3_row_gap(&v, w.slop).unwrap();
                    a.raw_gap[i][s] = v.gap;
                    a.approach[i][s] = v.state.approach;
                    a.closing_gap[i][s] = v.state.closing;
                }
            }
            if let Some(v) = vels.as_mut() {
                v[self.ends[0][i] as usize] = body_vel(w.a.vel);
                v[self.ends[1][i] as usize] = body_vel(w.b.vel);
            }
        }
    }
    fn gather(
        &self,
        aux: Option<&PackAux>,
        vels: Option<&[BodyVel]>,
        poses: Option<&[BodyPose]>,
        bodies: Option<&[Body]>,
        speeds: Option<&[(f32, f32)]>,
    ) -> k::P3Packed {
        let mut lanes = [k::P3PackLane::default(); 4];
        for (i, lane) in lanes.iter_mut().enumerate() {
            let [ia, ib] = [self.ends[0][i], self.ends[1][i]];
            let [a, b] = [0, 1].map(|e| {
                let h = self.ends[e][i] as usize;
                let mut z = bodies.map(|b| end(&b[h])).unwrap_or_default();
                z.mass = self.inverse[e].0[i];
                if let Some(p) = poses {
                    z.p = vec(p[h].p);
                    z.q = quat(p[h].rot);
                }
                if let Some(v) = vels {
                    z.vel = vel(v[h].v, v[h].spin);
                }
                z
            });
            let n = read(self.normal, i);
            let count = self.has.iter().map(|m| m[i] & 1).sum();
            let row = k::P3Row {
                ends: k::P3PartPair { i: ia, j: ib },
                n,
                count,
                mu: self.mu.0[i],
                depth: self.depth.0[i],
                swept: self.swept[i] != 0,
                has_coeff: true,
                restitution: aux.map_or(0., |x| x.restitution[i]),
                coeff: k::PcSoftCoeffs {
                    mass_scale: self.mass_scale.0[i],
                    impulse_scale: self.impulse_scale.0[i],
                    bias_rate: self.bias_rate.0[i],
                },
                basis: k::P3Basis {
                    first: read(self.basis[0], i),
                    second: read(self.basis[1], i),
                },
                ..Default::default()
            };
            let [p0, p1, p2, p3] = [0, 1, 2, 3].map(|j| {
                let s = self.order[i][j] as usize;
                let held = self.slots[s];
                let f = self.points[j];
                let mut p = k::P3RowSlot {
                    a: read(held.arms[0], i),
                    b: read(held.arms[1], i),
                    na: read(held.wn[0], i),
                    nb: read(held.wn[1], i),
                    kn: held.kn.0[i],
                    ta: read(f.wt[0][0], i),
                    tb: read(f.wt[0][1], i),
                    ua: read(f.wt[1][0], i),
                    ub: read(f.wt[1][1], i),
                    kt: k::GMV3 {
                        x: f.kt[0].0[i],
                        y: f.kt[1].0[i],
                        z: f.kt[2].0[i],
                    },
                    t: pair([self.t[j][0].0[i], self.t[j][1].0[i]]),
                    j: self.j[s].0[i],
                    gap: self.gap[s].0[i],
                    ..Default::default()
                };
                p.state.responded = self.responded[s][i] != 0;
                if let Some(x) = aux {
                    p.la = read(x.anchors[s][0], i);
                    p.lb = read(x.anchors[s][1], i);
                    p.gap = x.raw_gap[i][s];
                    p.state.approach = x.approach[i][s];
                    p.state.closing = x.closing_gap[i][s];
                }
                p
            });
            lane.row = row;
            lane.work = k::P3RowWork {
                a,
                b,
                n,
                p0,
                p1,
                p2,
                p3,
                slop: aux.map_or(0., |x| x.support_slop[i]),
                order: u32::from_le_bytes(self.order[i]),
                coupling: pair([self.coupling[0].0[i], self.coupling[1].0[i]]),
                ..Default::default()
            };
            lane.slot = u32::from_le_bytes(self.slot[i]);
            if let Some(x) = aux {
                lane.index = x.rows[i];
                lane.reach = pair(x.max_arm[i]);
            }
            if let Some(v) = speeds {
                let speed = |id: u32| {
                    let (x, y) = v[id as usize];
                    k::GMV2 { x, y }
                };
                lane.speed_a = speed(ia);
                lane.speed_b = speed(ib);
            }
        }
        let mut p = packed(self.len as usize, lanes);
        if let Some(x) = aux {
            p.bounced = x.bounced;
            p.closing = x.has_closing;
            p.may_bounce = x.may_bounce;
        }
        p
    }
    fn four_point_pack(&self) -> bool {
        k::p3_pack_full(&self.gather(None, None, None, None, None)).unwrap()
    }
    pub(crate) fn warm(&mut self, v: &mut [BodyVel]) {
        let input = self.gather(None, Some(v), None, None, None);
        let p = k::p3_pack_apply(&input, Default::default(), 4, false).unwrap();
        self.publish(&p, None, Some(v));
        #[cfg(test)]
        {
            self.whole[1] += p.full as u32;
        }
    }
    pub(crate) fn refresh(&mut self, a: &mut PackAux, poses: &[BodyPose]) {
        let input = self.gather(Some(a), None, Some(poses), None, None);
        let p = k::p3_pack_apply(&input, Default::default(), 2, false).unwrap();
        self.publish(&p, Some(a), None);
    }
    pub(crate) fn capture(
        &mut self,
        a: &mut PackAux,
        v: &[BodyVel],
        speed: &[(f32, f32)],
        h: f32,
        threshold: f32,
    ) -> bool {
        let input = self.gather(Some(a), Some(v), None, None, Some(speed));
        let c = k::P3RowLimit {
            h,
            threshold,
            ..Default::default()
        };
        let p = k::p3_pack_apply(&input, c, 3, false).unwrap();
        self.publish(&p, Some(a), None);
        p.may_bounce
    }
    pub(crate) fn bounce(
        &mut self,
        a: &mut PackAux,
        v: &mut [BodyVel],
        b: &[Body],
        c: PhysicsConfig,
    ) {
        let input = self.gather(Some(a), Some(v), None, Some(b), None);
        let p = k::p3_pack_apply(&input, limits(c, 0.), 7, false).unwrap();
        self.publish(&p, Some(a), Some(v));
    }
    pub(crate) fn bears_load(&self, a: &PackAux, i: usize) -> bool {
        let p = self.gather(Some(a), None, None, None, None);
        k::p3_pack_loaded(&unpacked(&p)[i]).unwrap()
    }
    pub(crate) fn writeback(&self, a: &PackAux, rows: &mut [Row]) {
        let p = self.gather(Some(a), None, None, None, None);
        for lane in &unpacked(&p)[..p.len as usize] {
            let w = k::p3_pack_writeback(lane).unwrap();
            let row = &mut rows[w.index as usize];
            for (i, v) in [w.p0, w.p1, w.p2, w.p3]
                .iter()
                .enumerate()
                .take(w.count as usize)
            {
                row.j[i] = v.j;
                row.t[i] = [v.t.x, v.t.y];
            }
        }
    }
    pub(crate) fn record_pushes(&self, a: &PackAux, rows: &[Row], dst: &mut Vec<ManifoldKey>) {
        let p = self.gather(Some(a), None, None, None, None);
        let mask = k::p3_pack_pushes(&p).unwrap();
        for (i, lane) in unpacked(&p).iter().enumerate() {
            if mask & (1 << i) != 0 {
                dst.push(rows[lane.index as usize].key);
            }
        }
    }
}
mod solve {
    use super::*;
    pub(crate) fn solve(
        p: &mut Pack,
        v: &mut [BodyVel],
        c: &PhysicsConfig,
        h: f32,
        relax: bool,
    ) -> u64 {
        kernel::<false>(p, v, (c, h), relax)
    }
    pub(super) fn kernel<const SEED: bool>(
        p: &mut Pack,
        v: &mut [BodyVel],
        (c, h): (&PhysicsConfig, f32),
        relax: bool,
    ) -> u64 {
        let input = p.gather(None, Some(v), None, None, None);
        let result =
            k::p3_pack_apply(&input, limits(*c, h), if relax { 6 } else { 5 }, SEED).unwrap();
        p.publish(&result, None, Some(v));
        #[cfg(test)]
        {
            p.whole[2] += result.whole as u32;
        }
        result.visits
    }
}
