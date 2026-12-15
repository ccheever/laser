mod k {
    include!(env!("PORT_ABI"));
}
use exact_game_3d::{Shape, Vertex};
use exact_game_core::math::{Quat, Vec3 as V};
use k::MgSpec as Spec;
pub fn linear_rgba(r: f32, g: f32, b: f32, a: f32) -> [u8; 4] {
    k::mg_rgba(r, g, b, a).unwrap().to_le_bytes()
}
#[derive(Clone, Debug)]
pub struct MeshBuilder {
    state: [u32; 5],
    v: Vec<u32>,
    t: Vec<u32>,
    external: Option<String>,
}
impl Default for MeshBuilder {
    fn default() -> Self {
        Self::new()
    }
}
fn spec(kind: u32, p: V, q: V, f: [f32; 4], n: u32, m: u32, colour: [u8; 4]) -> Spec {
    Spec {
        kind,
        x: p.x,
        y: p.y,
        z: p.z,
        u: q.x,
        v: q.y,
        w: q.z,
        a: f[0],
        b: f[1],
        c: f[2],
        d: f[3],
        n,
        m,
        colour: u32::from_le_bytes(colour),
        ..Spec::default()
    }
}
// The differential harness also runs the same facade with three vertices
// per loan. Total mesh sizes are independent of this transfer budget.
const WORDS: u32 = if cfg!(small_loans) { 21 } else { u32::MAX };
const BATCH: usize = if cfg!(small_loans) { 3 } else { 65535 };
fn pack(vertices: &[Vertex]) -> Vec<u32> {
    vertices
        .iter()
        .flat_map(|v| {
            let p = v.position;
            let n = v.normal;
            [
                p.x.to_bits(),
                p.y.to_bits(),
                p.z.to_bits(),
                n.x.to_bits(),
                n.y.to_bits(),
                n.z.to_bits(),
                u32::from_le_bytes(v.colour),
            ]
        })
        .collect()
}
impl MeshBuilder {
    pub fn new() -> Self {
        let mut state = [0; 5];
        k::mg_init(&mut state).unwrap();
        Self {
            state,
            v: vec![],
            t: vec![],
            external: None,
        }
    }
    fn append(
        &mut self,
        s: Spec,
        src: &[u32],
        tri: &[u32],
        paint: &mut dyn FnMut() -> Vec<u32>,
    ) -> &mut Self {
        let narrow = usize::BITS == 32;
        let plan = k::mg_plan(
            &s,
            &mut self.state,
            (src.len() / 7).try_into().unwrap(),
            tri,
            narrow,
        )
        .unwrap();
        if plan.code != 0 {
            return self;
        }
        let colours = paint();
        let (a, b) = (self.v.len(), self.t.len());
        self.v.resize(a + 7 * plan.vertices as usize, 0);
        self.t.resize(b + plan.indices as usize, 0);
        let code = k::mg_emit(
            &s,
            &mut self.state,
            src,
            tri,
            &colours,
            &mut self.v[a..],
            &mut self.t[b..],
            narrow,
        )
        .unwrap();
        assert_eq!(code, 0);
        self
    }
    fn solid(&mut self, s: Spec) -> &mut Self {
        self.append(s, &[], &[], &mut Vec::new)
    }
    pub fn add_box(&mut self, p: V, q: V, col: [u8; 4]) -> &mut Self {
        self.add_oriented_box(p, q, 0., 0., 0., col)
    }
    pub fn add_oriented_box(
        &mut self,
        p: V,
        q: V,
        yaw: f32,
        pitch: f32,
        roll: f32,
        col: [u8; 4],
    ) -> &mut Self {
        self.solid(spec(1, p, q, [yaw, pitch, roll, 0.], 0, 0, col))
    }
    pub fn add_gabled_roof(
        &mut self,
        p: V,
        w: f32,
        d: f32,
        h: f32,
        o: f32,
        col: [u8; 4],
    ) -> &mut Self {
        self.solid(spec(2, p, V::ZERO, [w, d, h, o], 0, 0, col))
    }
    pub fn add_arched_roof(
        &mut self,
        p: V,
        w: f32,
        d: f32,
        h: f32,
        n: u32,
        col: [u8; 4],
    ) -> &mut Self {
        self.solid(spec(3, p, V::ZERO, [w, d, h, 0.], n, 0, col))
    }
    pub fn add_tapered_cylinder(
        &mut self,
        p: V,
        q: V,
        a: f32,
        b: f32,
        n: u32,
        capped: bool,
        col: [u8; 4],
    ) -> &mut Self {
        self.solid(spec(4, p, q, [a, b, 0., 0.], n, capped as u32, col))
    }
    pub fn add_sagging_wire(
        &mut self,
        p: V,
        q: V,
        sag: f32,
        radius: f32,
        n: u32,
        m: u32,
        col: [u8; 4],
    ) -> &mut Self {
        self.solid(spec(5, p, q, [sag, radius, 0., 0.], n, m, col))
    }
    pub fn add_foliage_cluster(
        &mut self,
        p: V,
        radius: f32,
        n: u32,
        lean: [f32; 2],
        seed: u32,
        base: [u8; 4],
        tip: [u8; 4],
    ) -> &mut Self {
        let mut s = spec(6, p, V::ZERO, [radius, lean[0], lean[1], 0.], n, 0, base);
        s.seed = seed;
        s.tip = u32::from_le_bytes(tip);
        self.solid(s)
    }
    fn import(&mut self, s: Spec, shape: &Shape, paint: &mut dyn FnMut() -> Vec<u32>) -> &mut Self {
        let n = u64::try_from(shape.vertices.len()).unwrap();
        let m = u64::try_from(shape.indices.len()).unwrap();
        let count = u64::try_from(self.v.len() / 7).unwrap() + n;
        let indices = u64::try_from(self.t.len()).unwrap() + m;
        if k::mg_windows(count, indices, WORDS).unwrap() {
            // Validate against the full shape before splitting into loans.
            let mut next = self.state;
            if k::mg_part(&s, &mut next, n, &[]).unwrap() != 0 {
                self.state = next;
                return self;
            }
            // The last chunk decides divisibility before any earlier bad index.
            for part in shape.indices.chunks(BATCH).rev() {
                if k::mg_part(&s, &mut next, n, part).unwrap() != 0 {
                    self.state = next;
                    return self;
                }
            }
            if k::mg_total(&mut next, s.kind, n, indices).unwrap() != 0 {
                self.state = next;
                return self;
            }
            let colours = paint();
            let mut colour_parts = colours.chunks(BATCH);
            for part in shape.vertices.chunks(BATCH) {
                let src = pack(part);
                let mut local = [0; 5];
                let start = self.v.len();
                self.v.resize(start + src.len(), 0);
                let code = k::mg_emit(
                    &s,
                    &mut local,
                    &src,
                    &[],
                    colour_parts.next().unwrap_or_default(),
                    &mut self.v[start..],
                    &mut [],
                    usize::BITS == 32,
                )
                .unwrap();
                assert_eq!(code, 0);
            }
            for part in shape.indices.chunks(BATCH) {
                let start = self.t.len();
                self.t.extend_from_slice(part);
                assert_eq!(
                    k::mg_rebase(self.state[0], &mut self.t[start..]).unwrap() as usize,
                    part.len()
                );
            }
            self.state = next;
            return self;
        }
        if k::mg_import(&s, &mut self.state, n, m).unwrap() != 0 {
            return self;
        }
        self.append(s, &pack(&shape.vertices), &shape.indices, paint)
    }
    pub fn add_shape(&mut self, shape: &Shape, offset: V, rot: Quat, col: [u8; 4]) -> &mut Self {
        self.import(
            spec(7, offset, V::ZERO, [rot.x, rot.y, rot.z, rot.w], 0, 0, col),
            shape,
            &mut Vec::new,
        )
    }
    pub fn add_height_grid(
        &mut self,
        min: [f32; 2],
        max: [f32; 2],
        sx: u32,
        sz: u32,
        height: impl FnMut(f32, f32) -> f32,
        mut colour: impl FnMut(f32, f32, f32) -> [u8; 4],
    ) -> &mut Self {
        match Shape::try_heightfield_bounds(min, max, sx, sz, 1e-5, height) {
            Ok(grid) => self.import(
                Spec {
                    kind: 8,
                    ..Default::default()
                },
                &grid,
                &mut || {
                    grid.vertices
                        .iter()
                        .map(|v| {
                            let p = v.position;
                            u32::from_le_bytes(colour(p.x, p.y, p.z))
                        })
                        .collect()
                },
            ),
            Err(e) => {
                self.external.get_or_insert(e);
                self.solid(Spec {
                    kind: 9,
                    ..Default::default()
                })
            }
        }
    }
    pub fn finish(mut self) -> Result<Shape, String> {
        let n = u64::try_from(self.v.len() / 7).unwrap();
        let m = u64::try_from(self.t.len()).unwrap();
        let mut offset = 0;
        let code = if k::mg_windows(n, m, WORDS).unwrap() {
            let mut code = k::mg_header(&mut self.state, m).unwrap();
            if code == 0 {
                for (i, vertices) in self.v.chunks(BATCH * 7).enumerate() {
                    code = k::mg_vertices(&mut self.state, vertices).unwrap();
                    if code != 0 {
                        offset = i * BATCH;
                        break;
                    }
                }
            }
            if code == 0 {
                // Lend positions by index. Missing loans are reported by K.
                let position = |id: u32| {
                    let start = id as usize * 7;
                    self.v.get(start..start + 3).unwrap_or_default()
                };
                for (i, tri) in self.t.chunks_exact(3).enumerate() {
                    code = k::mg_face(
                        &mut self.state,
                        position(tri[0]),
                        position(tri[1]),
                        position(tri[2]),
                    )
                    .unwrap();
                    if code != 0 {
                        offset = i;
                        break;
                    }
                }
            }
            code
        } else {
            k::mg_finish(&mut self.state, &self.v, &self.t).unwrap()
        };
        if code != 0 {
            return Err(message(
                code,
                offset + self.state[3] as usize,
                self.state[4],
                &self.t,
                self.external,
            ));
        }
        let vertices = self
            .v
            .chunks_exact(7)
            .map(|w| {
                let p = |i: usize| {
                    V::new(
                        f32::from_bits(w[i]),
                        f32::from_bits(w[i + 1]),
                        f32::from_bits(w[i + 2]),
                    )
                };
                Vertex::new(p(0), p(3)).colour(w[6].to_le_bytes())
            })
            .collect();
        Ok(Shape {
            vertices,
            indices: self.t,
        })
    }
}
include!("message.rs");
