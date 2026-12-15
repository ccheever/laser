use super::{flags, k, links, local, Entity, Hier, Pose, World, WorldMatrix, WorldPose};
use crate::math::{Quat, Vec3};

#[derive(Clone, Copy)]
pub(super) struct Matrix(pub [[f32; 4]; 4]);
impl Matrix {
    pub(super) fn columns(self) -> [[f32; 4]; 4] {
        self.0
    }
}

#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub(super) pose: Pose,
    pub(super) matrix: Option<Matrix>,
}

pub(super) const ROOT: Frame = Frame {
    pose: Pose::IDENTITY,
    matrix: None,
};

fn words(p: Pose) -> [u32; 10] {
    let (t, q, s) = (p.translation, p.rotation, p.scale);
    [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(f32::to_bits)
}
pub(super) fn pose(bits: &[u32]) -> Pose {
    let f = |i: usize| f32::from_bits(bits[i]);
    Pose {
        translation: Vec3::new(f(0), f(1), f(2)),
        rotation: Quat {
            x: f(3),
            y: f(4),
            z: f(5),
            w: f(6),
        },
        scale: Vec3::new(f(7), f(8), f(9)),
    }
}
impl Frame {
    pub(super) fn packed(self) -> [u32; 23] {
        let mut a = [0; 23];
        a[..10].copy_from_slice(&words(self.pose));
        if let Some(m) = self.matrix {
            a[10] = 1;
            for (dst, col) in a[11..].chunks_exact_mut(3).zip(m.0) {
                dst.copy_from_slice(&col.map(f32::to_bits)[..3]);
            }
        }
        a
    }
    pub(super) fn child(self, p: Option<Pose>, h: &Hier, root: bool) -> Self {
        let mut dst = [0.0; 23];
        let data = p.map(words);
        let charge = k::gc_tree_compose(
            &self.packed(),
            data.as_ref().map_or(&[], |w| &w[..]),
            root,
            flags(h),
            &mut dst,
        )
        .unwrap();
        let a = dst.map(f32::to_bits);
        assert!(charge < 2);
        h.count(|c| c.compositions += charge as u64);
        let matrix = (a[10] != 0).then(|| {
            let mut m = [[0.0; 4]; 4];
            for (col, src) in m.iter_mut().zip(a[11..].chunks_exact(3)) {
                for (x, y) in col.iter_mut().zip(src) {
                    *x = f32::from_bits(*y);
                }
            }
            m[3][3] = 1.0;
            Matrix(m)
        });
        Self {
            pose: pose(&a),
            matrix,
        }
    }
    pub(super) fn stored(w: &World, e: Option<Entity>) -> Self {
        let parented = e.is_some_and(|x| links(w, x).parent.is_some());
        let present = e.is_some_and(|x| w.store.has::<crate::Transform>(x));
        match k::gc_tree_stored_source(e.is_some(), parented, present).unwrap() {
            0 => ROOT,
            1 => Self {
                pose: local(w, e.unwrap()).unwrap(),
                matrix: None,
            }
            .admit(&w.hier),
            2 => Self {
                pose: w.store.require::<WorldPose>(e.unwrap()).0,
                matrix: w.store.get::<WorldMatrix>(e.unwrap()).map(|m| Matrix(m.0)),
            },
            _ => unreachable!(),
        }
    }
    fn admit(self, h: &Hier) -> Self {
        let mut dst = [0.0; 23];
        assert_eq!(
            k::gc_tree_compose(&ROOT.packed(), &words(self.pose), true, flags(h), &mut dst)
                .unwrap(),
            1
        );
        let a = dst.map(f32::to_bits);
        Self {
            pose: pose(&a),
            matrix: None,
        }
    }
}
