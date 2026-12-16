// Integration-only ABI surface. Tests are appended verbatim by prepare.py.
include!(concat!(env!("O"), "/bindings.rs"));
use exact_game_data::{
    About, Data, DecodeError, Field, Fields, Form, Reader, Record, SavedField, Shape, Told, Writer,
};
use ffi as k;
pub use ffi::{Quat, Vec2, Vec3};
use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};
pub mod shader_fns;
pub mod mix {
    use crate::ffi as k;
    pub const TEXT: &str = include_str!(concat!(env!("O"), "/mix.wgsl"));
    pub fn exact_lerp(a: f32, b: f32, t: f32) -> f32 {
        k::gm_lerp(a, b, t).unwrap()
    }
    pub fn exact_colour_weight(t: f32) -> u32 {
        k::gm_weight(t).unwrap()
    }
    pub fn exact_colour_channel(a: u32, b: u32, w: u32) -> u32 {
        k::gm_colour_channel(a, b, w).unwrap()
    }
    pub fn exact_colour(a: u32, b: u32, t: f32) -> u32 {
        k::gm_colour(a, b, t).unwrap()
    }
    pub mod pose {
        pub const TEXT: &str = include_str!(concat!(env!("O"), "/pose.wgsl"));
        pub fn exact_pose_mix(a: f32, b: f32, t: f32) -> f32 {
            crate::ffi::gm_pose_mix(a, b, t).unwrap()
        }
    }
}
macro_rules! unary {
    ($($name:ident:$call:ident),*)=>{$(pub fn $name(x:f32)->f32{k::$call(x).unwrap()})*};
}
unary!(sin:gm_sin,cos:gm_cos,tan:gm_tan,asin:gm_asin,acos:gm_acos,atan:gm_atan,
    exp:gm_exp,ln:gm_ln,log2:gm_log2,floor:gm_floor,ceil:gm_ceil,round:gm_round,sqrt:gm_sqrt);
pub fn atan2(y: f32, x: f32) -> f32 {
    k::gm_atan2(y, x).unwrap()
}
pub fn powf(x: f32, y: f32) -> f32 {
    k::gm_powf(x, y).unwrap()
}
pub fn sin_cos(x: f32) -> (f32, f32) {
    let v = k::gm_sin_cos(x).unwrap();
    (v.sine, v.cosine)
}

pub trait Lerp: Copy {
    fn lerp(self, to: Self, t: f32) -> Self;
    #[doc(hidden)]
    fn array<const N: usize>(a: [Self; N], b: [Self; N], t: f32) -> [Self; N] {
        std::array::from_fn(|i| a[i].lerp(b[i], t))
    }
}
macro_rules! scalar {
    ($t:ty,$one:ident,$many:ident) => {
        impl Lerp for $t {
            fn lerp(self, to: Self, t: f32) -> Self {
                k::$one(self, to, t).unwrap()
            }
            fn array<const N: usize>(mut a: [Self; N], b: [Self; N], t: f32) -> [Self; N] {
                for (left,right) in a.chunks_mut(4096).zip(b.chunks(4096)) {
                    assert!(k::$many(left, right, t).unwrap());
                }
                a
            }
        }
    };
}
scalar!(u8, gm_channel, gm_array_u8);
scalar!(f32, gm_lerp, gm_array_f32);
impl<T: Lerp, const N: usize> Lerp for [T; N] {
    fn lerp(self, to: Self, t: f32) -> Self {
        T::array(self, to, t)
    }
}

// Marshal contiguous rows without changing the public record layout.
macro_rules! rows {
    ($call:ident, $pack:expr, $unpack:expr) => {
        fn array<const N: usize>(a: [Self; N], b: [Self; N], t: f32) -> [Self; N] {
            let mut left = a.map($pack);
            let right = b.map($pack);
            for (l,r) in left.chunks_mut(4096).zip(right.chunks(4096)) {
                assert!(k::$call(l.as_flattened_mut(), r.as_flattened(), t).unwrap());
            }
            left.map($unpack)
        }
    };
}
macro_rules! traits {
    ($ty:ty,$eq:ident,$default:ident) => {
        impl PartialEq for $ty {
            fn eq(&self, b: &Self) -> bool {
                k::$eq(*self, *b).unwrap()
            }
        }
        impl Default for $ty {
            fn default() -> Self {
                k::$default().unwrap()
            }
        }
    };
}
traits!(Vec2, gm_v2_eq, gm_v2_default);
traits!(Vec3, gm_v3_eq, gm_v3_default);
traits!(Quat, gm_q_eq, gm_q_default);
impl PartialEq for Pose {
    fn eq(&self, b: &Self) -> bool {
        k::gm_pose_eq(&self.raw(), &b.raw()).unwrap()
    }
}

// K supplies the public record name, ordered tags and field labels. Rust
// owns the caller's Formatter and renders each borrowed field through it.
fn debug_record(
    kind: u32,
    fields: &[&dyn std::fmt::Debug],
    f: &mut std::fmt::Formatter<'_>,
) -> std::fmt::Result {
    let shape = k::gm_shape(kind).unwrap();
    let mut record = f.debug_struct(name(shape.name, 4));
    for i in 0..shape.fields {
        let field = k::gm_field(kind, i).unwrap();
        record.field(name(field.name, field.length), fields[field.tag as usize]);
    }
    record.finish()
}
macro_rules! debug {
    ($ty:ty,$kind:literal,$($field:ident),+) => {
        impl std::fmt::Debug for $ty {
            fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {
                debug_record($kind,&[$(&self.$field),+],f)
            }
        }
    }
}
debug!(Vec2, 2, x, y);
debug!(Vec3, 3, x, y, z);
debug!(Quat, 4, x, y, z, w);
debug!(Pose, 10, translation, rotation, scale);

macro_rules! vector {
    ($v:ty, $add:ident,$sub:ident,$mul:ident,$scale:ident,$div:ident,$neg:ident,
        $dot:ident,$squared:ident,$len:ident,$unit:ident,$lerp:ident,$($field:ident),+)=>{
        impl $v {
            pub const fn new($($field:f32),+)->Self{Self{$($field),+}}
            pub const fn splat(v:f32)->Self{Self{$($field:v),+}}
            pub const ZERO:Self=Self::splat(0.);
            pub const ONE:Self=Self::splat(1.);
            pub fn dot(self,b:Self)->f32{k::$dot(self,b).unwrap()}
            pub fn length_squared(self)->f32{k::$squared(self).unwrap()}
            pub fn length(self)->f32{k::$len(self).unwrap()}
            pub fn normalize_or_zero(self)->Self{k::$unit(self).unwrap()}
        }
        impl Add for $v {type Output=Self;fn add(self,b:Self)->Self{k::$add(self,b).unwrap()}}
        impl Sub for $v {type Output=Self;fn sub(self,b:Self)->Self{k::$sub(self,b).unwrap()}}
        impl Mul for $v {type Output=Self;fn mul(self,b:Self)->Self{k::$mul(self,b).unwrap()}}
        impl Mul<f32> for $v {type Output=Self;fn mul(self,b:f32)->Self{k::$scale(self,b).unwrap()}}
        impl Div<f32> for $v {type Output=Self;fn div(self,b:f32)->Self{k::$div(self,b).unwrap()}}
        impl Neg for $v {type Output=Self;fn neg(self)->Self{k::$neg(self).unwrap()}}
        impl AddAssign for $v {fn add_assign(&mut self,b:Self){*self=k::$add(*self,b).unwrap()}}
        impl SubAssign for $v {fn sub_assign(&mut self,b:Self){*self=k::$sub(*self,b).unwrap()}}
        impl MulAssign<f32> for $v {fn mul_assign(&mut self,b:f32){*self=k::$scale(*self,b).unwrap()}}
        impl Lerp for $v {
            rows!(gm_array_f32,|v| [$(v.$field),+], |[$($field),+]| Self{$($field),+});
            fn lerp(self,b:Self,t:f32)->Self{k::$lerp(self,b,t).unwrap()}}
    }
}
vector!(
    Vec2,
    gm_v2_add,
    gm_v2_sub,
    gm_v2_mul,
    gm_v2_scale,
    gm_v2_div,
    gm_v2_neg,
    gm_v2_dot,
    gm_v2_length_squared,
    gm_v2_length,
    gm_v2_unit,
    gm_v2_lerp,
    x,
    y
);
vector!(
    Vec3,
    gm_v3_add,
    gm_v3_sub,
    gm_v3_mul,
    gm_v3_scale,
    gm_v3_div,
    gm_v3_neg,
    gm_v3_dot,
    gm_v3_length_squared,
    gm_v3_length,
    gm_v3_unit,
    gm_v3_lerp,
    x,
    y,
    z
);
impl Vec2 {
    pub const X: Self = Self::new(1., 0.);
    pub const Y: Self = Self::new(0., 1.);
    pub fn rotate(self, angle: f32) -> Self {
        k::gm_v2_rotate(self, angle).unwrap()
    }
}
impl Vec3 {
    pub const X: Self = Self::new(1., 0., 0.);
    pub const Y: Self = Self::new(0., 1., 0.);
    pub const Z: Self = Self::new(0., 0., 1.);
    pub fn cross(self, b: Self) -> Self {
        k::gm_cross(self, b).unwrap()
    }
}
#[cfg(test)]
fn near_unit_scale(square: f32) -> Option<f32> {
    let v = k::gm_near_scale(square).unwrap();
    (v != 0.).then_some(v)
}
impl Quat {
    pub const IDENTITY: Self = Self {
        x: 0.,
        y: 0.,
        z: 0.,
        w: 1.,
    };
    pub const UNIT_BAND: f32 = 1e-5;
    pub const MIN_UNIT_SQUARED: f32 = f32::MIN_POSITIVE;
    pub fn from_axis_angle(axis: Vec3, angle: f32) -> Self {
        k::gm_axis(axis, angle).unwrap()
    }
    pub fn from_columns(x: Vec3, y: Vec3, z: Vec3) -> Self {
        k::gm_columns(x, y, z).unwrap()
    }
    pub fn length(self) -> f32 {
        k::gm_q_length(self).unwrap()
    }
    pub fn unit(self) -> Self {
        k::gm_q_unit(self).unwrap()
    }
    pub fn normalize(self) -> Self {
        k::gm_q_normalize(self).unwrap()
    }
    pub fn inverse(self) -> Self {
        k::gm_q_inverse(self).unwrap()
    }
    pub fn rotate(self, v: Vec3) -> Vec3 {
        k::gm_q_rotate(self, v).unwrap()
    }
    pub fn dot(self, b: Self) -> f32 {
        k::gm_q_dot(self, b).unwrap()
    }
}
impl Mul for Quat {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        k::gm_q_mul(self, b).unwrap()
    }
}
impl Lerp for Quat {
    rows!(gm_array_q, |v| [v.x, v.y, v.z, v.w], |[x, y, z, w]| Self {
        x,
        y,
        z,
        w
    });
    fn lerp(self, b: Self, t: f32) -> Self {
        k::gm_q_lerp(self, b, t).unwrap()
    }
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct Pose {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}
impl From<k::GMPose> for Pose {
    fn from(p: k::GMPose) -> Self {
        Self {
            translation: p.t,
            rotation: p.q,
            scale: p.s,
        }
    }
}
impl Pose {
    pub const IDENTITY: Self = Self {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        scale: Vec3::ONE,
    };
    pub const MAX_DRAWN_TURN: f32 = 2.0943952;
    fn raw(self) -> k::GMPose {
        k::GMPose {
            t: self.translation,
            q: self.rotation,
            s: self.scale,
        }
    }
    pub fn admission_keeps_bits(self) -> bool {
        k::gm_keeps_bits(&self.raw()).unwrap()
    }
    pub fn admitted(self) -> Self {
        k::gm_admitted(&self.raw()).unwrap().into()
    }
    pub fn transform(self, v: Vec3) -> Vec3 {
        k::gm_transform(&self.raw(), v).unwrap()
    }
    pub fn compose(self, b: Self) -> Self {
        k::gm_compose(&self.raw(), &b.raw()).unwrap().into()
    }
    pub fn between(a: Self, b: Self, t: f32, c: bool) -> Self {
        k::gm_between(&a.raw(), &b.raw(), t, c).unwrap().into()
    }
    pub fn between_unsigned(a: Self, b: Self, t: f32, c: bool) -> Self {
        k::gm_between_unsigned(&a.raw(), &b.raw(), t, c)
            .unwrap()
            .into()
    }
    pub fn between_as_given(a: Self, b: Self, t: f32, c: bool) -> Self {
        k::gm_between_as_given(&a.raw(), &b.raw(), t, c)
            .unwrap()
            .into()
    }
}
impl Default for Pose {
    fn default() -> Self {
        k::gm_pose_default().unwrap().into()
    }
}
impl Lerp for Pose {
    rows!(
        gm_array_pose,
        |v| {
            let k::GMPose { t, q, s } = v.raw();
            [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z]
        },
        |[a, b, c, x, y, z, w, d, e, f]| Self {
            translation: Vec3::new(a, b, c),
            rotation: Quat { x, y, z, w },
            scale: Vec3::new(d, e, f)
        }
    );
    fn lerp(self, b: Self, t: f32) -> Self {
        k::gm_pose_lerp(&self.raw(), &b.raw(), t).unwrap().into()
    }
}

const NAMES: &str = include_str!(concat!(env!("O"), "/names.txt"));
fn name(start: u32, len: u32) -> &'static str {
    &NAMES[start as usize..(start + len) as usize]
}
fn shape(kind: u32) -> Shape {
    let s = k::gm_shape(kind).unwrap();
    let fields = (0..s.fields)
        .map(|i| {
            let f = k::gm_field(kind, i).unwrap();
            Field {
                tag: f.tag,
                name: name(f.name, f.length),
                shape: if f.child == 0 {
                    Shape::F32
                } else {
                    shape(f.child)
                },
                default: None,
            }
        })
        .collect();
    Shape::Record(Record {
        id: s.id,
        name: name(s.name, 4),
        fields,
        retired: Default::default(),
    })
}
fn default_bytes(tag: u32, w: &mut Writer) {
    let mut buf = [0; 16];
    let r = k::gm_default_bytes(tag, &mut buf).unwrap();
    w.raw(&buf[..r.at as usize])
}
fn about(kind: u32) -> About {
    // Mirror the original static lifetime. K chooses every child and
    // whether a callback is present, including for the first field.
    static FIELDS: std::sync::OnceLock<[Told; 3]> = std::sync::OnceLock::new();
    let a = k::gm_about(kind, 0).unwrap();
    let fields: &'static [Told] = if a.told == 0 {
        &[]
    } else {
        let table = FIELDS.get_or_init(|| {
            std::array::from_fn(|i| {
                let info = k::gm_about(kind, i as u32).unwrap();
                let callbacks: [fn(&mut Writer); 3] = [
                    |w| default_bytes(0, w),
                    |w| default_bytes(1, w),
                    |w| default_bytes(2, w),
                ];
                Told {
                    unit: "",
                    default: info.has_default.then_some(callbacks[i]),
                    about: match info.child {
                        2 => Vec2::about,
                        3 => Vec3::about,
                        4 => Quat::about,
                        10 => Pose::about,
                        _ => unreachable!(),
                    },
                }
            })
        });
        &table[..a.told as usize]
    };
    let s = k::gm_shape(kind).unwrap();
    About::Record(
        name(s.name, 4),
        Fields {
            form: if a.named {
                Form::Named
            } else {
                Form::Positional
            },
            fields,
            marked: &exact_game_data::DESCRIBED,
        },
    )
}
macro_rules! data {
    ($ty:ty,$kind:literal,$encode:expr,$value:ident) => {
        impl SavedField for $ty {
            const INLINE: bool = true;
        }
        impl Data for $ty {
            fn encode(&self, w: &mut Writer) {
                let mut bytes = [0; 40];
                let result = ($encode)(*self, &mut bytes).unwrap();
                assert_eq!(result.status, 0);
                w.raw(&bytes[..result.at as usize])
            }
            fn decode(r: &mut Reader) -> Result<Self, DecodeError> {
                let mut words = [0; 10];
                let bytes = r.rest();
                let window = &bytes[..bytes.len().min(4 * $kind)];
                let read = k::gm_decode($kind, window, &mut words).unwrap();
                r.take(read.at as usize)?;
                if read.status != 0 {
                    return Err(DecodeError::End {
                        at: r.position() + r.rest().len(),
                    });
                }
                Ok(k::$value(&words).unwrap().into())
            }
            fn shape() -> Shape {
                shape($kind)
            }
            fn about() -> About {
                about($kind)
            }
        }
    };
}
data!(Vec2, 2, k::gm_v2_encode, gm_v2_value);
data!(Vec3, 3, k::gm_v3_encode, gm_v3_value);
data!(Quat, 4, k::gm_q_encode, gm_q_value);
data!(
    Pose,
    10,
    |p: Pose, b| k::gm_pose_encode(&p.raw(), b),
    gm_pose_value
);
