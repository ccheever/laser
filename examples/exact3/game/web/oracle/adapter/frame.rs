//! Numeric projection for the GPU device K wire module. The input declarations
//! are the dependency's original record! and variants! invocations.
use exact_gpu_device::*;

trait Flat {
    fn pack(&self, words: &mut Vec<u32>) -> u32;
}

fn append(w: &mut Vec<u32>, fields: &[u32]) -> u32 {
    let p = u32::try_from(w.len()).unwrap();
    w.extend(fields);
    p
}

macro_rules! word {
    ($($t:ty),*)=>{$(impl Flat for $t{
        fn pack(&self,_:&mut Vec<u32>)->u32{*self as u32}
    })*};
}
word!(u8, u32, i32, bool);
impl Flat for u64 {
    fn pack(&self, w: &mut Vec<u32>) -> u32 {
        append(w, &[*self as u32, (*self >> 32) as u32])
    }
}
macro_rules! newtype {
    ($($t:ident),*)=>{$(impl Flat for $t{
        fn pack(&self,w:&mut Vec<u32>)->u32{self.0.pack(w)}
    })*};
}
newtype!(SurfaceId, Scalar, BufferUsage, TextureUsage, Capabilities);
#[cfg(not(target_arch = "wasm32"))]
newtype!(ShaderKey);
impl<T> Flat for Handle<T> {
    fn pack(&self, w: &mut Vec<u32>) -> u32 {
        append(w, &[self.index, self.generation])
    }
}
impl<T: Flat> Flat for Vec<T> {
    fn pack(&self, w: &mut Vec<u32>) -> u32 {
        let at = w.len();
        w.resize(at + 1 + self.len(), 0);
        w[at] = self.len().try_into().unwrap();
        for (i, x) in self.iter().enumerate() {
            w[at + 1 + i] = x.pack(w);
        }
        at.try_into().unwrap()
    }
}
impl<T: Flat, const N: usize> Flat for [T; N] {
    fn pack(&self, w: &mut Vec<u32>) -> u32 {
        let a: [u32; N] = std::array::from_fn(|i| self[i].pack(w));
        append(w, &a)
    }
}
impl<T: Flat> Flat for Option<T> {
    fn pack(&self, w: &mut Vec<u32>) -> u32 {
        self.as_ref().map_or(0, |v| {
            let x = v.pack(w);
            append(w, &[x])
        })
    }
}
impl Flat for String {
    fn pack(&self, w: &mut Vec<u32>) -> u32 {
        self.as_bytes().to_vec().pack(w)
    }
}
macro_rules! record {
    ($name:ident { $($field:ident : $ty:ty),* $(,)? }) => {
        impl Flat for $name {
            fn pack(&self,w:&mut Vec<u32>)->u32 {
                let fields=[$(self.$field.pack(w)),*];
                append(w,&fields)
            }
        }
    };
}
macro_rules! variants {
    ($(#[doc = $doc:literal])* $name:ident { $($(#[native_only = $target:literal])? $variant:ident $(($($field:ident : $ty:ty),*))? $({$($key:ident : $kind:ty),*})? = $tag:literal),* $(,)? }) => {
        impl Flat for $name {
            fn pack(&self,w:&mut Vec<u32>)->u32 {
                let tagged=matches!(stringify!($name),"BindingResource"|"ColorLoad"|"DepthLoad"|"Presentation"|"PresentTarget"|"Command");
                match self {
                    $($(#[cfg(not(target_arch=$target))])? Self::$variant $(($($field),*))? $({$($key),*})? => {
                        let fields=&[$tag,$($(Flat::pack($field,w)),*)? $($(Flat::pack($key,w)),*)?];
                        if tagged {append(w,fields)}else{$tag}
                    }),*
                }
            }
        }
    };
}
include!("gpu_types.in");

pub fn project(frame: &Frame) -> Vec<u32> {
    let mut w = vec![0; 128];
    w[1] = frame.pack(&mut w);
    w[0] = w.len().try_into().unwrap();
    w
}
