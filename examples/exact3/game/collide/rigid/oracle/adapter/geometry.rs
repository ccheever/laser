#[derive(Clone, Debug)]
pub struct PartGeometry([u64; 44]);
impl PartialEq for PartGeometry {
    fn eq(&self, other: &Self) -> bool {
        !k::rg_changed(&self.0, &other.0, 0, self.0[0] == 2).unwrap()
    }
}
impl PartFeature {
    pub const FACE: u32 = 0x80000000;
    fn unpack(a: &[u64]) -> Self {
        Self {
            ordinal: a[0] as u32,
            exposed: a[1] != 0,
        }
    }
}
fn row(part: &Option<PartGeometry>) -> &[u64] {
    part.as_ref().map_or(&[], |g| &g.0[..])
}
impl Change {
    pub fn moved(&self) -> Moved {
        [Moved::Shape, Moved::Faces, Moved::Adjacency]
            [k::rg_moved(row(&self.old), row(&self.new)).unwrap() as usize]
    }
}
impl PartGeometry {
    fn get(&self, op: u32, piece: u8, n: u8) -> Option<[u64; 18]> {
        let mut b = [0; 18];
        (k::rg_part(&self.0, op, piece.into(), n.into(), &mut b).unwrap() != 0).then_some(b)
    }
    pub fn pieces(&self) -> u8 {
        self.get(0, 0, 0).unwrap()[0] as u8
    }
    pub fn sided(&self) -> Sided {
        [Sided::Solid, Sided::Front, Sided::OneWay][self.get(0, 0, 0).unwrap()[1] as usize]
    }
    pub fn vertex(&self, piece: u8, n: u8) -> Option<[f32; 3]> {
        Some(point(&self.get(1, piece, n)?))
    }
    pub fn feature(&self, piece: u8, f: Feature) -> Option<PartFeature> {
        let (op, n) = match f {
            Feature::Vertex(n) => (2, n),
            Feature::Edge(n) => (3, n),
            Feature::Face(n) => (4, n),
        };
        Some(PartFeature::unpack(&self.get(op, piece, n)?))
    }
    pub fn patch(&self, piece: u8, n: u8) -> Option<Patch> {
        Some(Patch::unpack(&self.get(5, piece, n)?))
    }
    pub fn across(&self, piece: u8, n: u8) -> Option<Across> {
        let b = self.get(6, piece, n)?;
        Some(Across {
            part: Part::cell(cell(b[0])),
            piece: b[1] as u8,
            edge: b[2] as u8,
            patch: Patch::unpack(&b[3..]),
            ghost: point(&b[5..]),
        })
    }
    pub fn outline(&self) -> impl Iterator<Item = Segment> + '_ {
        (0..4).filter_map(|i| {
            let b = self.get(7, 0, i)?;
            let pt = |j: usize| [real(b[j]), real(b[j + 1])];
            Some(Segment {
                face: b[0] as u8,
                ordinal: b[1] as u32,
                patch: Patch::unpack(&b[2..]),
                ends: [pt(4), pt(11)],
                corners: [PartFeature::unpack(&b[6..]), PartFeature::unpack(&b[13..])],
                ghosts: [(b[8] != 0).then(|| pt(9)), (b[15] != 0).then(|| pt(16))],
            })
        })
    }
    pub fn bounds(&self) -> Window {
        window(&self.get(8, 0, 0).unwrap())
    }
    pub fn supports(&self, face: u8, a: Approach) -> bool {
        self.supports_with(face, a, Faults::NONE)
    }
    pub fn supports_with(&self, face: u8, a: Approach, f: Faults) -> bool {
        k::rg_supports(
            &self.0,
            face.into(),
            a.bottom,
            a.descent,
            a.held,
            a.slop.into(),
            f.bits(),
        )
        .unwrap()
    }
}

#[derive(Clone, Copy)]
enum Pages<'a> {
    Tiles(&'a Layer),
    Field(&'a PagedMap<[i32; 2], f32>, Grid),
}
impl Pages<'_> {
    fn grid(self) -> Vec<u64> {
        match self {
            Self::Field(_, g) => g.words().to_vec(),
            Self::Tiles(_) => Vec::new(),
        }
    }
    fn chunks(self) -> u64 {
        match self {
            Self::Tiles(l) => count(l.chunks()),
            _ => 0,
        }
    }
    fn field(self) -> bool {
        matches!(self, Self::Field(..))
    }
    fn read(self, p: u64) -> u64 {
        match self {
            Self::Tiles(l) => l.get(cell(p)).flags.into(),
            Self::Field(m, _) => m.get(&cell(p)).copied().map_or(u64::MAX, raw),
        }
    }
    fn geometry(self, p: u64, f: Faults, listed: u32) -> Option<PartGeometry> {
        let mut g = PartGeometry([0; 44]);
        let read = |i: usize| {
            let mut address = [0];
            if k::rg_neighbour(p, self.field(), u32::try_from(i).unwrap(), &mut address).unwrap() {
                self.read(address[0])
            } else {
                0
            }
        };
        let present = match self {
            Self::Field(_, grid) => {
                if !k::rg_inside(&grid.words(), p).unwrap() {
                    return None;
                }
                match k::rg_cell(
                    p,
                    f.bits(),
                    &grid.words(),
                    &std::array::from_fn::<_, 16, _>(read),
                    &mut g.0,
                )
                .unwrap()
                {
                    0 => false,
                    1 => true,
                    6 => panic!("a receipt holds every sample of its grid"),
                    7 => panic!("a receipt's grid lines are finite"),
                    _ => unreachable!(),
                }
            }
            Self::Tiles(_) => k::rg_tile(
                p,
                f.bits(),
                listed,
                &std::array::from_fn::<_, 9, _>(read),
                &mut g.0,
            )
            .unwrap(),
        };
        present.then_some(g)
    }
    fn cells(self, owner: Entity, w: Window, f: Faults) -> Result<Cells, SourceError> {
        let mut b = [0; 2];
        match k::rg_window(
            &self.grid(),
            &[pack(w.min), pack(w.max)].concat(),
            f.bits(),
            &mut b,
        )
        .unwrap()
        {
            0 => Ok(Cells {
                first: cell(b[0]),
                last: cell(b[1]),
            }),
            7 => panic!("a receipt's grid lines are finite"),
            _ => Err(SourceError::Window { owner }),
        }
    }
}
impl TileReceipt {
    fn pages(&self) -> Pages<'_> {
        Pages::Tiles(&self.layer)
    }
    fn span_words(&self) -> [u64; 2] {
        self.span.map(key)
    }
    pub fn cells_with(&self, w: Window, f: Faults) -> Result<Cells, SourceError> {
        self.pages().cells(self.owner, w, f)
    }
}
impl HeightReceipt {
    fn pages(&self) -> Pages<'_> {
        Pages::Field(&self.samples, self.grid)
    }
    fn span_words(&self) -> [u64; 2] {
        self.span.map(raw)
    }
}
macro_rules! accepted {
    ($name:ident) => {
        impl Accepted for $name {
            fn owner(&self) -> Entity {
                self.owner
            }
            fn planar(&self) -> Result<(), SourceError> {
                k::rg_planar(self.pages().field())
                    .unwrap()
                    .then_some(())
                    .ok_or(SourceError::PlanarSection { owner: self.owner })
            }
            fn cells(&self, w: Window) -> Result<Cells, SourceError> {
                self.pages().cells(self.owner, w, Faults::NONE)
            }
            fn extent(&self) -> Option<Window> {
                let [lo, hi] = self.span_words();
                let mut b = [0; 6];
                match k::rg_extent(&self.pages().grid(), lo, hi, &mut b).unwrap() {
                    0 => None,
                    1 => Some(window(&b)),
                    7 => panic!("a receipt's grid lines are finite"),
                    _ => unreachable!(),
                }
            }
            fn part(
                &self,
                p: Part,
                budget: &mut Budget,
            ) -> Result<Option<PartGeometry>, SourceError> {
                budget.visit(self.owner)?;
                Ok(self.pages().geometry(p.bits(), budget.faults, 0))
            }
            fn list(
                &self,
                r: &[Cells],
                budget: &mut Budget,
                each: &mut dyn FnMut(Part, PartGeometry),
            ) -> Result<(), SourceError> {
                let mut b = [0; 3];
                let f = budget.faults;
                let status = k::rg_list(
                    f.bits(),
                    self.pages().chunks(),
                    &range_words(r),
                    budget.limit[0],
                    budget.used[0],
                    &mut b,
                )
                .unwrap();
                if status == 9 {
                    panic!("attempt to subtract with overflow")
                }
                budget.used[0] = b[0];
                if status != 1 {
                    let mut listed = 0;
                    merged(r, f, |c| {
                        if let Some(g) = self.pages().geometry(key(c), f, listed) {
                            each(Part::cell(c), g);
                            listed += 1;
                        }
                    })
                }
                if status != 0 {
                    return Err(budget.capacity(self.owner, 0, b[1], b[2]));
                }
                Ok(())
            }
        }
    };
}
accepted!(TileReceipt);
accepted!(HeightReceipt);
