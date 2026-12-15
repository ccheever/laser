use crate::hier::{InHierarchy, Links, WorldMatrix};
use crate::math::{Pose, Quat, Vec3};
use crate::{components, gc, Component, Data};

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Transform(pub Pose);

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(debug_assertions, derive(Data))]
pub struct WorldPose(pub Pose);

pub(crate) fn pack(p: Pose) -> [f32;10] {
    let (t,r,s)=(p.translation,p.rotation,p.scale);
    [t.x,t.y,t.z,r.x,r.y,r.z,r.w,s.x,s.y,s.z]
}

pub(crate) fn unpack(a: &[f32]) -> Pose {
    Pose {
        translation:Vec3::new(a[0],a[1],a[2]),
        rotation:Quat{x:a[3],y:a[4],z:a[5],w:a[6]},
        scale:Vec3::new(a[7],a[8],a[9]),
    }
}

impl crate::World {
    #[cfg(debug_assertions)]
    pub fn pose_admissions(&self) -> u64 { self.pose_admissions.get() }

    pub fn admit_world_pose(&self, index:u32,row:&WorldPose) -> Pose {
        #[cfg(debug_assertions)]
        let (raw,count)=(self.hier.fault(crate::HierFault::CopyAsGiven),self.pose_admissions.get());
        #[cfg(not(debug_assertions))]
        let (raw,count)=(false,0);
        let slot=self.store.slot::<WorldPose>();
        let pages=self.store.columns()[slot].pages()!=0;
        let own=gc::gc_pose_needs_slot(pages,raw,cfg!(debug_assertions)).unwrap()
            && self.store.own_has_slot(slot,index);
        let mut dst=[0.;10];
        let _next=gc::gc_pose_admit(&pack(row.0),pages,own,raw,cfg!(debug_assertions),count,&mut dst).unwrap();
        #[cfg(debug_assertions)]
        self.pose_admissions.set(_next);
        unpack(&dst)
    }
}

impl crate::Read<'_> {
    fn observe_pose(&self, request:u32,entity:Option<crate::Entity>) {
        match request {
            1 => self.column::<WorldPose>(),
            2 => self.row::<WorldPose>(entity.unwrap()),
            _ => unreachable!(),
        }
    }
    pub fn admit_pose_slot(&self,index:u32,row:&WorldPose) -> Pose {
        self.observe_pose(gc::gc_read_admit_pose_slot().unwrap(),None);
        self.world.admit_world_pose(index,row)
    }
    pub fn admit_world_pose(&self,entity:crate::Entity,row:&WorldPose) -> Pose {
        self.observe_pose(gc::gc_read_admit_world_pose().unwrap(),Some(entity));
        self.world.admit_world_pose(entity.index,row)
    }
}

#[allow(unsafe_code)]
pub(crate) fn bind_fallback(store:&mut exact_game_store::Store) {
    assert!(gc::gc_pose_bind_fallback(Transform::INDEX,WorldPose::INDEX).unwrap());
    // SAFETY: both transparent wrappers have exactly Pose's layout and validity.
    unsafe { store.set_fallback::<Transform, WorldPose>() };
}
