use super::{links, local, Hier, WorldMatrix};
use crate::math::Pose;
use crate::pose::{pack, unpack, WorldPose};
use crate::{gc, Entity, World};

fn faults(_h: &Hier) -> u32 {
    #[cfg(debug_assertions)]
    return u32::try_from(_h.faults.get() & u64::from(u32::MAX)).unwrap();
    #[cfg(not(debug_assertions))]
    0
}

pub(super) fn finite(p: Pose) -> bool {
    gc::gc_pose_is_finite(&pack(p)).unwrap()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Affine([[f32; 4]; 4]);

impl Affine {
    pub(super) fn columns(self) -> [[f32; 4]; 4] {
        let mut dst = [[0.; 4]; 4];
        gc::gc_pose_columns(self.0.as_flattened(), dst.as_flattened_mut()).unwrap();
        dst
    }
    pub(super) fn mul(self, other: Self) -> Self {
        let mut dst = [[0.; 4]; 4];
        gc::gc_pose_mul(
            self.0.as_flattened(),
            other.0.as_flattened(),
            dst.as_flattened_mut(),
        )
        .unwrap();
        Self(dst)
    }
    pub(super) fn finite(self) -> bool {
        gc::gc_pose_matrix_finite(self.0.as_flattened()).unwrap()
    }
    pub(super) fn invertible(self, h: &Hier) -> bool {
        gc::gc_pose_invertible(self.0.as_flattened(), faults(h)).unwrap()
    }
    pub(super) fn inverse(self, h: &Hier) -> Self {
        let mut dst = [[0.; 4]; 4];
        gc::gc_pose_inverse(self.0.as_flattened(), faults(h), dst.as_flattened_mut()).unwrap();
        Self(dst)
    }
    pub(super) fn nearest(self, h: &Hier) -> Pose {
        let mut dst = [0.; 10];
        gc::gc_pose_nearest(self.0.as_flattened(), faults(h), &mut dst).unwrap();
        unpack(&dst)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Frame {
    pub(super) pose: Pose,
    pub(super) matrix: Option<Affine>,
}

pub(super) const ROOT: Frame = Frame {
    pose: Pose::IDENTITY,
    matrix: None,
};

impl Frame {
    fn pack(self) -> [f32; 26] {
        let mut a = [0.; 26];
        a[..10].copy_from_slice(&pack(self.pose));
        if let Some(m) = self.matrix {
            a[10..].copy_from_slice(m.0.as_flattened());
        }
        a
    }

    fn unpack(a: [f32; 26], has: bool) -> Self {
        let matrix = has.then(|| {
            let mut m = [[0.; 4]; 4];
            m.as_flattened_mut().copy_from_slice(&a[10..]);
            Affine(m)
        });
        Self {
            pose: unpack(&a),
            matrix,
        }
    }

    pub(super) fn child(self, local: Option<Pose>, h: &Hier, root: bool) -> Self {
        let mask = faults(h);
        h.count(|c| {
            let next = gc::gc_pose_compositions(c.compositions, local.is_some(), mask).unwrap();
            assert!(!next.overflow, "attempt to add with overflow");
            c.compositions = next.count;
        });
        let mut dst = [0.; 26];
        let has = gc::gc_pose_child(
            &self.pack(),
            &pack(local.unwrap_or_default()),
            self.matrix.is_some(),
            local.is_some(),
            root,
            mask,
            &mut dst,
        )
        .unwrap();
        Self::unpack(dst, has)
    }

    pub(super) fn affine(self) -> Affine {
        let mut dst = [[0.; 4]; 4];
        gc::gc_pose_affine(&self.pack(), self.matrix.is_some(), dst.as_flattened_mut()).unwrap();
        Affine(dst)
    }

    pub(super) fn stored(w: &World, e: Option<Entity>) -> Self {
        let parented = e.is_some_and(|e| links(w, e).parent.is_some());
        let request = gc::gc_pose_stored_request(e.is_some(), parented).unwrap();
        let mut src = ROOT;
        let mut present = false;
        match request {
            0 => (),
            1 => {
                let p = local(w, e.unwrap());
                present = p.is_some();
                src.pose = p.unwrap_or_default();
            }
            2 => {
                let e = e.unwrap();
                src.matrix = w.store.get::<WorldMatrix>(e).map(|m| Affine(m.0));
                let row = w.store.get::<WorldPose>(e);
                let why =
                    gc::gc_pose_stored_refusal(request, row.is_some(), w.store.alive(e)).unwrap();
                let name = std::any::type_name::<WorldPose>();
                match why {
                    0 => src.pose = row.unwrap().0,
                    1 => panic!("entity {e} has no `{name}`"),
                    2 => panic!("entity {e} is not alive, so it has no `{name}`"),
                    _ => unreachable!(),
                }
            }
            _ => unreachable!(),
        }
        let mut dst = [0.; 26];
        let has = gc::gc_pose_stored(
            request,
            &src.pack(),
            present,
            src.matrix.is_some(),
            faults(&w.hier),
            &mut dst,
        )
        .unwrap();
        Self::unpack(dst, has)
    }
}
