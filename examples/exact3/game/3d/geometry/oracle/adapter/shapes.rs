use g3_native as k;

fn pack(v: &Vertex) -> k::G3Vertex {
    let p = v.position;
    let n = v.normal;
    k::G3Vertex {
        x: p.x.to_bits(),
        y: p.y.to_bits(),
        z: p.z.to_bits(),
        nx: n.x.to_bits(),
        ny: n.y.to_bits(),
        nz: n.z.to_bits(),
        rgba: u32::from_le_bytes(v.colour),
    }
}
fn unpack(v: k::G3Vertex) -> Vertex {
    let f = f32::from_bits;
    Vertex {
        position: Vec3::new(f(v.x), f(v.y), f(v.z)),
        normal: Vec3::new(f(v.nx), f(v.ny), f(v.nz)),
        colour: v.rgba.to_le_bytes(),
    }
}
impl Vertex {
    pub fn new(p: Vec3, n: Vec3) -> Self {
        unpack(
            k::g3_vertex_new(
                p.x.to_bits(),
                p.y.to_bits(),
                p.z.to_bits(),
                n.x.to_bits(),
                n.y.to_bits(),
                n.z.to_bits(),
            )
            .unwrap(),
        )
    }
    pub fn colour(self, c: [u8; 4]) -> Self {
        unpack(k::g3_vertex_colour(&pack(&self), u32::from_le_bytes(c)).unwrap())
    }
}
pub(crate) fn sizes(what: &str, values: &[f32]) {
    let words: Vec<_> = values.iter().map(|x| x.to_bits()).collect();
    assert!(
        k::g3_shape_sizes(&words).unwrap(),
        "{what}: one is not positive and finite; give positive, finite sizes"
    );
}
pub(crate) fn publish(words: &[u32], mut indices: Vec<u32>, r: k::G3Shape) -> Shape {
    let vertices = words
        .chunks_exact(7)
        .skip(r.vertex_first as usize)
        .take(r.vertex_count as usize)
        .map(|p| {
            unpack(k::G3Vertex {
                x: p[0],
                y: p[1],
                z: p[2],
                nx: p[3],
                ny: p[4],
                nz: p[5],
                rgba: p[6],
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(vertices.len(), r.vertex_count as usize);
    assert_eq!(r.index_first, 0);
    assert!(indices.len() >= r.index_count as usize);
    indices.truncate(r.index_count as usize);
    Shape { vertices, indices }
}
fn build(kind: u32, xyz: [f32; 3], n: u32, m: u32) -> Shape {
    let [x, y, z] = xyz.map(f32::to_bits);
    let size = k::g3_shape_plan(kind, x, y, z, n, m).unwrap();
    match size.status {
        0 => (),
        1 => {
            let what = [
                "a cuboid's half extents",
                "a plane's half extents",
                "a sphere's radius",
                "a cylinder's radius and half height",
                "a capsule's radius and half height",
                "a cone's radius and half height",
                "a ring's inner and outer radii",
                "a torus's major and minor radii",
            ][kind as usize];
            panic!("{what}: one is not positive and finite; give positive, finite sizes");
        }
        2 => panic!(
            "a ring's inner radius ({}) must be less than its outer radius ({})",
            xyz[0], xyz[1]
        ),
        3 => panic!("a shape is turned in {n} segments: give from 3 to 256"),
        4 => panic!("a torus's segment counts ({n}, {m}) must be in 3..=256"),
        _ => unreachable!(),
    }
    let mut v = vec![0; size.completed as usize * 7];
    let mut ix = vec![0; size.remaining as usize];
    let r = match kind {
        0 => k::g3_shape_cuboid(x, y, z, &mut v, &mut ix),
        1 => k::g3_shape_plane(x, y, &mut v, &mut ix),
        2 => k::g3_shape_sphere(x, n, &mut v, &mut ix),
        3 => k::g3_shape_cylinder(x, y, n, &mut v, &mut ix),
        4 => k::g3_shape_capsule(x, y, n, &mut v, &mut ix),
        5 => k::g3_shape_cone(x, y, n, &mut v, &mut ix),
        6 => k::g3_shape_ring(x, y, n, &mut v, &mut ix),
        7 => k::g3_shape_torus(x, y, n, m, &mut v, &mut ix),
        _ => unreachable!(),
    }
    .unwrap();
    assert_eq!(
        (u64::from(r.vertex_count), u64::from(r.index_count)),
        (size.completed, size.remaining)
    );
    publish(&v, ix, r)
}
impl Shape {
    pub fn cuboid(half: Vec3) -> Self {
        build(0, [half.x, half.y, half.z], 0, 0)
    }
    pub fn plane(x: f32, z: f32) -> Self {
        build(1, [x, z, 0.], 0, 0)
    }
    pub fn sphere(r: f32, n: u32) -> Self {
        build(2, [r, 0., 0.], n, 0)
    }
    pub fn cylinder(r: f32, h: f32, n: u32) -> Self {
        build(3, [r, h, 0.], n, 0)
    }
    pub fn capsule(r: f32, h: f32, n: u32) -> Self {
        build(4, [r, h, 0.], n, 0)
    }
    pub fn cone(r: f32, h: f32, n: u32) -> Self {
        build(5, [r, h, 0.], n, 0)
    }
    pub fn ring(r: f32, h: f32, n: u32) -> Self {
        build(6, [r, h, 0.], n, 0)
    }
    pub fn torus(r: f32, h: f32, n: u32, m: u32) -> Self {
        build(7, [r, h, 0.], n, m)
    }
    pub(crate) fn empty() -> Self {
        publish(&[], Vec::new(), k::g3_shape_empty().unwrap())
    }
    fn words(&self) -> Vec<u32> {
        self.vertices
            .iter()
            .flat_map(|v| {
                let p = pack(v);
                [p.x, p.y, p.z, p.nx, p.ny, p.nz, p.rgba]
            })
            .collect()
    }
    pub(crate) fn bounds(&self) -> (Vec3, Vec3) {
        let b = k::g3_shape_bounds(&self.words()).unwrap();
        let f = f32::from_bits;
        (
            Vec3::new(f(b.low_x), f(b.low_y), f(b.low_z)),
            Vec3::new(f(b.high_x), f(b.high_y), f(b.high_z)),
        )
    }
    pub(crate) fn bytes(&self, out: &mut Vec<u8>) {
        let p = self.words();
        let i = out.len();
        out.resize(i + p.len() * 4, 0);
        assert!(k::g3_shape_bytes(&p, &mut out[i..]).unwrap());
    }
}
