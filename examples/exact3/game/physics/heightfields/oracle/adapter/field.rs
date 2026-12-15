use crate::k::*;
use exact_game_math::Vec3 as V;
use exact_game_physics_3d::{mesh_windows, Registration, StepError, TriMesh3D};

pub fn register(reg: Registration) -> Registration {
    install(reg, false)
}
pub fn register_rolling(reg: Registration) -> Registration {
    install(reg, true)
}
fn install(reg: Registration, rolling: bool) -> Registration {
    match hf_registration(rolling).unwrap() {
        1 => mesh_windows::register::<Grid>(reg),
        2 => mesh_windows::register_rolling::<Grid>(reg),
        _ => unreachable!(),
    }
}
pub trait Heightfield: Sized {
    fn heightfield(
        cells: [u32; 2],
        origin: [f32; 2],
        spacing: [f32; 2],
        heights: &[f32],
    ) -> Result<Self, StepError>;
}
const REPAIR: [&str; 10] = [
    "",
    "heightfield has no cells. Supply at least one cell on each axis",
    "heightfield exceeds 65536 cells. Split the field or reduce its resolution",
    "heightfield samples do not fill the grid. Supply (nx + 1) times (nz + 1) heights",
    "heightfield origin outside the local range. Place the terrain with its body pose",
    "invalid heightfield spacing. Supply two positive finite lengths",
    "invalid heightfield height. Supply finite local heights within 1048576 of zero",
    "heightfield extent exceeds the local range. Reduce spacing or split the grid",
    "heightfield coordinates collapse. Increase spacing or move the local origin toward zero",
    "short output loan",
];
impl Heightfield for TriMesh3D {
    fn heightfield(
        [nx, nz]: [u32; 2],
        [ox, oz]: [f32; 2],
        [sx, sz]: [f32; 2],
        h: &[f32],
    ) -> Result<Self, StepError> {
        let count = hf_count(nx, nz, u64::try_from(h.len()).unwrap()).unwrap();
        if count != 0 {
            return Err(StepError::Invalid(REPAIR[count as usize]));
        }
        let mut v = vec![0.; h.len() * 3];
        let mut t = vec![[0; 3]; (nx * nz * 2) as usize];
        let status = hf_mesh(nx, nz, ox, oz, sx, sz, h, &mut v, t.as_flattened_mut()).unwrap();
        if status != 0 {
            return Err(StepError::Invalid(REPAIR[status as usize]));
        }
        Self::seal(
            v.chunks_exact(3)
                .map(|p| V::new(p[0], p[1], p[2]))
                .collect(),
            t,
        )
    }
}
#[derive(Default)]
pub(crate) struct Grid {
    x: Vec<f32>,
    z: Vec<f32>,
    ids: Vec<u32>,
    kind: u32,
}
impl mesh_windows::Index for Grid {
    fn read(mesh: &TriMesh3D) -> Option<Self> {
        let (v, t) = mesh.topology();
        u32::try_from(v.len().checked_mul(3)?).ok()?;
        u32::try_from(t.len().checked_mul(3)?).ok()?;
        let data: Vec<_> = v.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
        let stride = hf_read(&data, t.as_flattened()).unwrap() as usize;
        if stride == 0 {
            return None;
        }
        let mut x = vec![0.; stride];
        let mut z = vec![0.; v.len() / stride];
        let ids = mesh.triangle_clusters();
        u32::try_from(ids.len()).ok()?;
        let kind = hf_axes(&data, &mut x, &mut z, &ids).unwrap();
        assert_ne!(kind, 0);
        Some(Self { x, z, ids, kind })
    }
    fn clusters(&self, [[a, b], [c, d]]: [[f64; 2]; 2], mut visit: impl FnMut(usize)) {
        let query = |dst: &mut [u32]| {
            hf_window(&self.x, &self.z, &self.ids, self.kind == 2, a, b, c, d, dst).unwrap()
        };
        let mut local = [0; 32];
        let n = query(&mut local);
        let mut larger;
        let visits = if n & 0x80000000 != 0 {
            assert_ne!(n, u32::MAX);
            larger = vec![0; (n & 0x7fffffff) as usize];
            assert_eq!(query(&mut larger) as usize, larger.len());
            &larger[..]
        } else {
            &local[..n as usize]
        };
        for id in visits {
            visit(*id as usize)
        }
    }
}
