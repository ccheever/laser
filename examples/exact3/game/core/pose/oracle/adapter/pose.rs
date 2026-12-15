use crate::hier::{InHierarchy, Links, WorldMatrix};
use crate::math::{Pose, Quat, Vec3};
use crate::{components, gc, Component, Data};

#[repr(transparent)]
#[derive(Clone, Copy, Debug)]
pub struct Transform(pub Pose);

#[repr(transparent)]
#[derive(Clone, Copy, Debug)]
pub struct WorldPose(pub Pose);

pub(crate) fn pack(p: Pose) -> [f32; 10] {
    let (t, r, s) = (p.translation, p.rotation, p.scale);
    [t.x, t.y, t.z, r.x, r.y, r.z, r.w, s.x, s.y, s.z]
}

pub(crate) fn unpack(a: &[f32]) -> Pose {
    Pose {
        translation: Vec3::new(a[0], a[1], a[2]),
        rotation: Quat {
            x: a[3],
            y: a[4],
            z: a[5],
            w: a[6],
        },
        scale: Vec3::new(a[7], a[8], a[9]),
    }
}

impl crate::World {
    #[cfg(debug_assertions)]
    pub fn pose_admissions(&self) -> u64 {
        gc::gc_world_pose_admissions(self.pose_admissions.get()).unwrap()
    }

    pub fn admit_world_pose(&self, index: u32, row: &WorldPose) -> Pose {
        #[cfg(debug_assertions)]
        let (raw, count) = (
            self.hier.fault(crate::HierFault::CopyAsGiven),
            self.pose_admissions.get(),
        );
        #[cfg(not(debug_assertions))]
        let (raw, count) = (false, 0);
        let slot = self.store.slot::<WorldPose>();
        let pages = self.store.columns()[slot].pages() != 0;
        let own = gc::gc_pose_needs_slot(pages, raw, cfg!(debug_assertions)).unwrap()
            && self.store.own_has_slot(slot, index);
        let mut dst = [0.; 10];
        let _next = gc::gc_pose_admit(
            &pack(row.0),
            pages,
            own,
            raw,
            cfg!(debug_assertions),
            count,
            &mut dst,
        )
        .unwrap();
        #[cfg(debug_assertions)]
        {
            assert!(!_next.overflow, "attempt to add with overflow");
            self.pose_admissions.set(_next.count);
        }
        unpack(&dst)
    }
}

impl crate::Read<'_> {
    fn observe_pose(&self, request: u32, entity: Option<crate::Entity>) {
        match request {
            1 => self.column::<WorldPose>(),
            2 => self.row::<WorldPose>(entity.unwrap()),
            _ => unreachable!(),
        }
    }
    pub fn admit_pose_slot(&self, index: u32, row: &WorldPose) -> Pose {
        self.observe_pose(gc::gc_read_admit_pose_slot().unwrap(), None);
        self.world.admit_world_pose(index, row)
    }
    pub fn admit_world_pose(&self, entity: crate::Entity, row: &WorldPose) -> Pose {
        self.observe_pose(gc::gc_read_admit_world_pose().unwrap(), Some(entity));
        self.world.admit_world_pose(entity.index, row)
    }
}

#[allow(unsafe_code)]
pub(crate) fn bind_fallback(store: &mut exact_game_store::Store) {
    assert!(gc::gc_pose_bind_fallback(Transform::INDEX, WorldPose::INDEX).unwrap());
    // SAFETY: both transparent wrappers have exactly Pose's layout and validity.
    unsafe { store.set_fallback::<Transform, WorldPose>() };
}

use crate::data as d;

macro_rules! value {
    ($name:ident) => {
        impl Default for $name {
            fn default() -> Self {
                let mut dst = [0.; 10];
                gc::gc_pose_default(&mut dst).unwrap();
                Self(unpack(&dst))
            }
        }
        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                gc::gc_pose_equal(&pack(self.0), &pack(other.0)).unwrap()
            }
        }
    };
}
value!(Transform);
value!(WorldPose);

// Cursor belongs to exact-game-data. It locates the field in evolved saves.
// The K decoder tells the reader exactly how much of that field to consume.
struct Field<const WORLD: bool>(Pose);
include!(env!("POSE_CONSUME"));
impl<const WORLD: bool> Data for Field<WORLD> {
    fn encode(&self, w: &mut d::Writer) {
        let words = pack(self.0).map(f32::to_bits);
        let mut bytes = [0; 40];
        let f = if WORLD {
            gc::gc_data_encode_world_pose
        } else {
            gc::gc_data_encode_transform
        };
        let n = f(&words, &mut bytes).unwrap();
        assert_eq!(n, 40);
        w.raw(&bytes)
    }
    fn decode(r: &mut d::Reader) -> Result<Self, d::DecodeError> {
        let src = r.rest();
        let mut words = [0; 10];
        let f = if WORLD {
            gc::gc_data_decode_world_pose
        } else {
            gc::gc_data_decode_transform
        };
        let n = f(&src[..src.len().min(40)], &mut words).unwrap();
        consume(r, n)?;
        Ok(Self(unpack(&words.map(f32::from_bits))))
    }
    fn shape() -> d::Shape {
        Pose::shape()
    }
    fn skip(r: &mut d::Reader) -> Result<(), d::DecodeError> {
        consume(
            r,
            gc::gc_data_skip_pose(u32::try_from(r.rest().len().min(40)).unwrap()).unwrap(),
        )
    }
}

macro_rules! wire {
    ($name:ident,$world:literal,$tag:literal,$inline:literal) => {
        const _: () = {
            static SLOTS: &[d::Slot] = &[d::Slot {
                tag: $tag,
                name: stringify!($tag),
                shape: Pose::shape,
                skip: d::skip::<Field<$world>>,
                default: None,
            }];
            fn descriptor() -> gc::GcPoseDescriptor {
                let desc = gc::gc_pose_descriptor($world).unwrap();
                assert_eq!(desc.id, d::fnv1a(<$name as d::Named>::NAME.as_bytes()));
                assert_eq!(desc.child, d::fnv1a(b"Pose"));
                assert_eq!(usize::try_from(desc.fields).unwrap(), SLOTS.len());
                assert_eq!(desc.tag, SLOTS[0].tag);
                assert_eq!(desc.inline_value, <$name as d::SavedField>::INLINE);
                assert_eq!(desc.defaulted, SLOTS[0].default.is_some());
                assert!(desc.positional);
                desc
            }
            impl d::Named for $name {
                const NAME: &'static str = stringify!($name);
            }
            impl d::SavedField for $name {
                const INLINE: bool = $inline;
            }
            impl Data for $name {
                fn encode(&self, w: &mut d::Writer) {
                    let _ = descriptor();
                    Field::<$world>(self.0).encode(w)
                }
                fn decode(r: &mut d::Reader) -> Result<Self, d::DecodeError> {
                    let mut cursor = d::Cursor::default();
                    cursor.plan(r, descriptor().id, SLOTS)?;
                    let value = cursor.field::<Field<$world>>(r)?;
                    cursor.finish(r);
                    Ok(Self(value.0))
                }
                fn skip(r: &mut d::Reader) -> Result<(), d::DecodeError> {
                    d::step(r, descriptor().id, SLOTS)
                }
                fn shape() -> d::Shape {
                    let desc = descriptor();
                    d::Shape::Record(d::Record {
                        id: desc.id,
                        name: d::shown(stringify!($name)),
                        fields: d::fields(SLOTS),
                        retired: d::Retired::default(),
                    })
                }
                fn about() -> d::About {
                    let _ = descriptor();
                    d::About::Record(
                        stringify!($name),
                        d::Fields {
                            form: d::Form::Positional,
                            fields: &[d::Told {
                                default: None,
                                unit: "",
                                about: Pose::about,
                            }],
                            marked: &d::DESCRIBED,
                        },
                    )
                }
            }
        };
    };
}
include!(env!("POSE_WIRE"));

// The marker impls and function pointers are static. Resolve the registration
// through the K list on every call, checking the typed backing table.
pub fn list() -> &'static crate::List {
    use crate::{By, Class};
    let typed = TYPED_LIST();
    assert_eq!(typed.id.0, gc::gc_pose_list_id().unwrap());
    for (i, c) in typed.columns.iter().enumerate() {
        let i = u32::try_from(i).unwrap();
        assert_eq!(c.id, gc::gc_pose_column_id(i).unwrap());
        let (class, writer) = match gc::gc_list(i).unwrap() {
            1 => (Class::Saved, By::Game),
            2 => (Class::Saved, By::Engine),
            3 => (Class::Derived, By::Engine),
            _ => unreachable!(),
        };
        assert_eq!(c.class, class);
        assert_eq!(c.writer, writer);
    }
    assert_eq!(
        gc::gc_list(u32::try_from(typed.columns.len()).unwrap()).unwrap(),
        0
    );
    typed
}
