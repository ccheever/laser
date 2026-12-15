use super::geometry::{pose, Box3};
use crate::rc_native as k;
use exact_game_core::math::Pose;

#[derive(Clone, Copy)]
pub(crate) struct Cell([u32; 11]);
impl Cell {
    pub fn contains(self, p: &Pose) -> bool {
        k::rc_cell_contains(&self.0, &pose(*p)).unwrap()
    }
}

pub(crate) struct Placement {
    pub code: u32,
    pub cell: Option<Cell>,
    pub bounds: Option<Box3>,
    pub settle: bool,
}
impl Placement {
    pub fn kept() -> Self {
        let tag = k::rc_kept().unwrap();
        assert_eq!(tag >> 32, 0);
        Self {
            code: tag as u32,
            cell: None,
            bounds: None,
            settle: false,
        }
    }
}

pub(crate) struct Grid {
    pub width: f32,
    #[cfg(debug_assertions)]
    pub radii: std::cell::Cell<u64>,
}
impl Grid {
    pub fn new(width: f32) -> Self {
        Self {
            width,
            #[cfg(debug_assertions)]
            radii: Default::default(),
        }
    }
    pub(crate) fn key(&self, b: Box3, p: Pose) -> u32 {
        let key = k::rc_grid_key(&b.raw(), &pose(p), self.width.to_bits()).unwrap();
        #[cfg(debug_assertions)]
        self.radii.set(self.radii.get() + (key >> 32));
        key as u32
    }
    pub(crate) fn place(&self, b: Box3, (a, z): (Pose, Pose)) -> Placement {
        let mut r = [0; 21];
        let pair = [pose(a), pose(z)];
        assert!(
            k::rc_place_cell(&b.raw(), pair.as_flattened(), self.width.to_bits(), &mut r).unwrap()
        );
        #[cfg(debug_assertions)]
        self.radii.set(self.radii.get() + u64::from(r[3]));
        let fit = k::RcBox3 {
            lo_x: r[15],
            lo_y: r[16],
            lo_z: r[17],
            hi_x: r[18],
            hi_y: r[19],
            hi_z: r[20],
        };
        Placement {
            code: r[0],
            cell: (r[1] != 0).then(|| Cell(r[4..15].try_into().unwrap())),
            bounds: k::rc_box_valid(&fit).unwrap().then(|| Box3::decoded(fit)),
            settle: r[2] != 0,
        }
    }
}
