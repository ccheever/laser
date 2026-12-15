fn count(n: usize) -> u64 {
    u64::try_from(n).expect("row count does not fit u64")
}
fn index(n: impl Into<u64>) -> usize {
    usize::try_from(n.into()).expect("index does not fit usize")
}
fn check_rows(n: usize, stride: u32) {
    assert!(
        k::rg_room(count(n), stride).unwrap(),
        "packed row count exceeds the K slice limit"
    );
}
fn version(since: u64, pending: u64) -> u64 {
    let mut dst = [0];
    assert!(
        k::rg_version(since, pending, &mut dst).unwrap(),
        "attempt to add with overflow"
    );
    dst[0]
}
fn raw(v: f32) -> u64 {
    v.to_bits() as u64
}
fn real(v: u64) -> f32 {
    f32::from_bits(v as u32)
}
fn pack(v: Vec3) -> [u64; 3] {
    [raw(v.x), raw(v.y), raw(v.z)]
}
fn vec3(a: &[u64]) -> Vec3 {
    Vec3::new(real(a[0]), real(a[1]), real(a[2]))
}
fn window(a: &[u64]) -> Window {
    Window {
        min: vec3(a),
        max: vec3(&a[3..]),
    }
}
fn point(a: &[u64]) -> [f32; 3] {
    std::array::from_fn(|i| real(a[i]))
}
fn key(x: [i32; 2]) -> u64 {
    Part::cell(x).bits()
}
fn cell(p: u64) -> [i32; 2] {
    let v = k::co_part_as_cell(p).unwrap();
    [(v >> 32) as i32, v as i32]
}
fn entity(e: Entity) -> u64 {
    u64::from(e.index) << 32 | u64::from(e.generation)
}
impl Faults {
    pub const NONE: Self = Self(0);
    pub fn of(f: &[Fault]) -> Self {
        Self(f.iter().fold(0, |a, b| k::rg_seed(a, *b as u32).unwrap()))
    }
    fn bits(self) -> u64 {
        k::rg_flags(self.0, cfg!(debug_assertions)).unwrap()
    }
}
impl Budget {
    pub fn new(visits: u64, retained: u64) -> Self {
        let mut b = [0; 4];
        k::rg_budget(visits, retained, &mut b).unwrap();
        Self {
            limit: [b[0], b[1]],
            used: [b[2], b[3]],
            faults: Faults::NONE,
        }
    }
    pub fn seeded(mut self, f: &[Fault]) -> Self {
        self.faults = Faults::of(f);
        self
    }
    pub fn used(&self, c: Charge) -> u64 {
        self.used[c as usize]
    }
    fn capacity(&self, owner: Entity, n: u64, needed: u64, available: u64) -> SourceError {
        let charge = [Charge::Visits, Charge::Retained][index(n)];
        SourceError::Capacity {
            owner,
            charge,
            limit: self.limit[index(n)],
            needed,
            available,
        }
    }
    fn visit(&mut self, owner: Entity) -> Result<(), SourceError> {
        let mut b = [0; 2];
        let status = k::rg_charge(
            self.limit[0],
            self.used[0],
            1,
            0,
            self.faults.bits(),
            &mut b,
        )
        .unwrap();
        if status == 2 {
            panic!("attempt to subtract with overflow")
        }
        if status == 0 {
            return Err(self.capacity(owner, 0, 1, b[0]));
        }
        self.used[0] = b[1];
        Ok(())
    }
}
impl Cells {
    pub const EMPTY: Self = Self {
        first: [0, 0],
        last: [-1, -1],
    };
    fn words(self, f: Faults) -> (u64, [u64; 6]) {
        let mut b = [0; 6];
        (
            k::rg_cells(key(self.first), key(self.last), f.bits(), &mut b).unwrap(),
            b,
        )
    }
    pub fn count(self) -> u128 {
        let (_, b) = self.words(Faults::NONE);
        (b[1] as u128) << 64 | b[0] as u128
    }
    pub fn names_apart(self) -> bool {
        self.words(Faults::NONE).1[3] != 0
    }
    pub fn is_empty(self) -> bool {
        self.words(Faults::NONE).1[2] != 0
    }
    pub fn halves(self) -> Option<[Self; 2]> {
        self.halves_with(Faults::NONE)
    }
    pub fn halves_with(self, f: Faults) -> Option<[Self; 2]> {
        let (n, b) = self.words(f);
        (n != 0).then(|| {
            [
                Self {
                    last: cell(b[4]),
                    ..self
                },
                Self {
                    first: cell(b[5]),
                    ..self
                },
            ]
        })
    }
}
fn range_words(r: &[Cells]) -> Vec<u64> {
    check_rows(r.len(), 2);
    r.iter().flat_map(|v| [key(v.first), key(v.last)]).collect()
}
fn merged(r: &[Cells], f: Faults, mut each: impl FnMut([i32; 2])) {
    check_rows(r.len(), 2);
    let words = range_words(r);
    let mut cursor = vec![0; words.len()];
    let mut sweep = [0; 8];
    let mut b = [0; 128];
    loop {
        let n = index(k::rg_merged(&words, f.bits(), &mut cursor, &mut sweep, &mut b).unwrap());
        for p in &b[..n] {
            each(cell(*p))
        }
        if n < b.len() {
            break;
        }
    }
}
#[cfg(test)]
fn mark(x: [i32; 2], v: u32) -> u64 {
    k::rg_mark(key(x), v.into()).unwrap()
}
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dyadic([u64; 4]);
#[cfg(test)]
impl Dyadic {
    fn call(self, op: u32, r: Self) -> Option<Self> {
        let mut d = Self([0; 4]);
        k::rg_dyadic(op, &self.0, &r.0, &mut d.0)
            .unwrap()
            .then_some(d)
    }
    fn of(v: f32) -> Self {
        Self([raw(v), 0, 0, 0]).call(0, Self([0; 4])).unwrap()
    }
    fn minus(self, r: Self) -> Option<Self> {
        self.call(1, r)
    }
    fn times(self, r: Self) -> Option<Self> {
        self.call(2, r)
    }
    fn over(self, r: Self) -> Option<Self> {
        self.call(3, r)
    }
    fn order(self, r: Self) -> std::cmp::Ordering {
        self.call(4, r).unwrap().0[0].cmp(&1)
    }
    fn narrow(self) -> Option<f32> {
        self.call(5, self).map(|d| real(d.0[0]))
    }
}
#[cfg(test)]
fn less(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]) -> Option<bool> {
    [Some(false), Some(true), None][k::rg_compare(
        &[a, b, c, d]
            .concat()
            .into_iter()
            .map(raw)
            .collect::<Vec<_>>(),
    )
    .unwrap() as usize]
}
impl Patch {
    fn unpack(a: &[u64]) -> Self {
        Self {
            kind: a[0],
            plane: a[1],
        }
    }
    pub fn words(self) -> [u64; 2] {
        [self.kind, self.plane]
    }
    #[cfg(test)]
    fn tile(face: u8, line: i64) -> Self {
        let mut d = [0; 2];
        k::rg_patch_tile(face.into(), line, &mut d).unwrap();
        Self::unpack(&d)
    }
    #[cfg(test)]
    fn facet(p: Part, i: u8, from: [f32; 3], x: [[f32; 2]; 2], z: [[f32; 2]; 2]) -> Self {
        let a = from
            .into_iter()
            .chain(x.into_iter().flatten())
            .chain(z.into_iter().flatten())
            .map(raw)
            .collect::<Vec<_>>();
        let mut d = [0; 2];
        k::rg_patch(p.bits(), i.into(), &a, &mut d).unwrap();
        Self::unpack(&d)
    }
}
impl Binding {
    pub fn meets(&self, on: u32, touches: u32) -> bool {
        k::rg_meets(self.on, self.touches, on, touches).unwrap()
    }
}
fn put_pose(a: &mut [u64], p: Pose) {
    a[..3].copy_from_slice(&pack(p.translation));
    let q = p.rotation;
    a[3..7].copy_from_slice(&[q.x, q.y, q.z, q.w].map(raw));
    a[7..10].copy_from_slice(&pack(p.scale));
}
impl SourceMotion {
    fn call(self, op: u32, f: Faults, data: &[u64]) -> (u64, [u64; 12]) {
        let mut a = [0; 27];
        match self {
            Self::Fixed => (),
            Self::Advance { previous, current } => {
                a[0] = 1;
                put_pose(&mut a[1..], previous);
                put_pose(&mut a[11..], current)
            }
            Self::Jump { previous, current } => {
                if let Some(p) = previous {
                    a[0] = 2;
                    put_pose(&mut a[1..], p)
                } else {
                    a[0] = 3
                }
                put_pose(&mut a[11..], current)
            }
        }
        a[21..21 + data.len()].copy_from_slice(data);
        let mut b = [0; 12];
        (k::rg_motion(op, f.bits(), &a, &mut b).unwrap(), b)
    }
    pub fn placement(self, at: Endpoint) -> Option<Pose> {
        let (n, b) = self.call(at as u32, Faults::NONE, &[]);
        (n != 0).then(|| Pose {
            translation: vec3(&b),
            rotation: Quat {
                x: real(b[3]),
                y: real(b[4]),
                z: real(b[5]),
                w: real(b[6]),
            },
            scale: vec3(&b[7..]),
        })
    }
    pub fn check(self, owner: Entity) -> Result<(), SourceError> {
        self.admitted(owner, Faults::NONE)
    }
    fn admitted(self, owner: Entity, f: Faults) -> Result<(), SourceError> {
        match self.call(6, f, &[]).0 {
            0 => Ok(()),
            _ => Err(SourceError::Trajectory { owner }),
        }
    }
    pub fn relative(self, at: Endpoint, p: [f64; 3]) -> Option<[f64; 3]> {
        let (n, b) = self.call(2 + at as u32, Faults::NONE, &p.map(f64::to_bits));
        (n != 0).then(|| std::array::from_fn(|i| f64::from_bits(b[i])))
    }
    pub fn approach(self, p: [[f64; 3]; 2], held: bool, slop: f32) -> Option<Approach> {
        self.approach_with(p, held, slop, Faults::NONE)
    }
    pub fn approach_with(
        self,
        p: [[f64; 3]; 2],
        held: bool,
        slop: f32,
        f: Faults,
    ) -> Option<Approach> {
        let (n, b) = self.call(
            4,
            f,
            &p.as_flattened()
                .iter()
                .map(|x| x.to_bits())
                .collect::<Vec<_>>(),
        );
        (n != 0).then(|| Approach {
            bottom: f64::from_bits(b[0]),
            descent: f64::from_bits(b[1]),
            held,
            slop,
        })
    }
    pub fn reach(self, owner: Entity, w: Window) -> Result<Reach, SourceError> {
        self.reach_with(owner, w, Faults::NONE)
    }
    pub fn reach_with(self, owner: Entity, w: Window, f: Faults) -> Result<Reach, SourceError> {
        let (n, b) = self.call(5, f, &[pack(w.min), pack(w.max)].concat());
        match n {
            6 => Ok(Reach::Path(window(&b))),
            7 => Ok(Reach::Ends {
                old: None,
                new: window(&b),
            }),
            12 => Ok(Reach::Ends {
                old: Some(window(&b)),
                new: window(&b[6..]),
            }),
            100 => Err(SourceError::Window { owner }),
            _ => Err(SourceError::Trajectory { owner }),
        }
    }
}
impl std::fmt::Display for SourceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (op, e, d, l, n, a) = match *self {
            Self::Window { owner } => (1, owner, 0, 0, 0, 0),
            Self::Grid { owner } => (2, owner, 0, 0, 0, 0),
            Self::Capacity {
                owner,
                charge,
                limit,
                needed,
                available,
            } => (3, owner, charge as u64, limit, needed, available),
            Self::Unrepresentable { owner, part } => (4, owner, part.bits(), 0, 0, 0),
            Self::Provenance { owner } => (5, owner, 0, 0, 0, 0),
            Self::Trajectory { owner } => (6, owner, 0, 0, 0, 0),
            Self::PlanarSection { owner } => (7, owner, 0, 0, 0, 0),
        };
        let mut dst = [0; 256];
        let len = k::rg_error(op, entity(e), d, l, n, a, &mut dst).unwrap();
        f.write_str(std::str::from_utf8(&dst[..index(len)]).unwrap())
    }
}
