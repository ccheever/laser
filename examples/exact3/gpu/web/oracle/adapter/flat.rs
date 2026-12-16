// Rust values at the K call boundary. No wire offsets or validation here.
use crate::*;
use gd_api::ffi as k;
pub trait Flat: Sized {
    fn pack(&self, w: &mut Vec<u32>) -> u32;
    fn read(w: &[u32], p: u32) -> Self;
}
pub fn append(w: &mut Vec<u32>, fields: &[u32]) -> u32 {
    let p = u32::try_from(w.len()).unwrap();
    w.extend(fields);
    p
}
macro_rules! word {
    ($($t:ty),*)=>{$(impl Flat for $t{
        fn pack(&self,_:&mut Vec<u32>)->u32{*self as u32}
        fn read(_:&[u32],p:u32)->Self{p as Self}
    })*};
}
word!(u8, u32, i32);
impl Flat for bool {
    fn pack(&self, _: &mut Vec<u32>) -> u32 {
        *self as u32
    }
    fn read(_: &[u32], p: u32) -> Self {
        p != 0
    }
}
impl Flat for u64 {
    fn pack(&self, w: &mut Vec<u32>) -> u32 {
        append(w, &[*self as u32, (*self >> 32) as u32])
    }
    fn read(w: &[u32], p: u32) -> Self {
        w[p as usize] as u64 | (w[p as usize + 1] as u64) << 32
    }
}
macro_rules! newtype {
    ($($t:ident),*)=>{$(impl Flat for $t{
        fn pack(&self,w:&mut Vec<u32>)->u32{self.0.pack(w)}
        fn read(w:&[u32],p:u32)->Self{Self(Flat::read(w,p))}
    })*};
}
newtype!(
    SubmissionId,
    SurfaceId,
    Scalar,
    BufferUsage,
    TextureUsage,
    Capabilities,
    ShaderKey
);
impl<T> Flat for Handle<T> {
    fn pack(&self, w: &mut Vec<u32>) -> u32 {
        append(w, &[self.index, self.generation])
    }
    fn read(w: &[u32], p: u32) -> Self {
        Self::new(w[p as usize], w[p as usize + 1])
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
        at as u32
    }
    fn read(w: &[u32], p: u32) -> Self {
        let i = p as usize;
        w[i + 1..i + 1 + w[i] as usize]
            .iter()
            .map(|&x| T::read(w, x))
            .collect()
    }
}
impl<T: Flat, const N: usize> Flat for [T; N] {
    fn pack(&self, w: &mut Vec<u32>) -> u32 {
        let a: [u32; N] = std::array::from_fn(|i| self[i].pack(w));
        append(w, &a)
    }
    fn read(w: &[u32], p: u32) -> Self {
        std::array::from_fn(|i| T::read(w, w[p as usize + i]))
    }
}
impl<T: Flat> Flat for Option<T> {
    fn pack(&self, w: &mut Vec<u32>) -> u32 {
        if let Some(v) = self {
            let x = v.pack(w);
            append(w, &[x])
        } else {
            0
        }
    }
    fn read(w: &[u32], p: u32) -> Self {
        (p != 0).then(|| T::read(w, w[p as usize]))
    }
}
impl Flat for String {
    fn pack(&self, w: &mut Vec<u32>) -> u32 {
        self.as_bytes().to_vec().pack(w)
    }
    fn read(w: &[u32], p: u32) -> Self {
        String::from_utf8(Vec::read(w, p)).unwrap()
    }
}
pub fn encode<T: Flat>(v: &T, dst: &mut Vec<u8>, mode: u32) -> usize {
    let mut w = vec![0; 128];
    w[1] = v.pack(&mut w);
    w[0] = w.len() as u32;
    // The Rust Vec is an output loan. Size the temporary for the largest
    // scalar and copy the successful prefix into a reusable exact loan.
    let mut out = vec![0; w.len() * 8 + 32];
    assert_eq!(k::gd_encode(&mut w, &mut out, mode, false).unwrap(), 0);
    dst.clear();
    dst.reserve_exact(w[2] as usize);
    dst.extend(&out[..w[2] as usize]);
    w[3] as usize
}
pub fn decode<T: Flat>(b: &[u8], mode: u32) -> Result<T, DecodeError> {
    let mut w = vec![0; 128 + 3 * b.len()];
    let code = k::gd_decode(&mut w, b, mode, false).unwrap();
    if code != 0 {
        let mut msg = [0; 160];
        let n = k::gd_error(&mut msg, code, mode).unwrap();
        let text = std::str::from_utf8(&msg[..n as usize]).unwrap();
        let label = LABELS
            .iter()
            .find(|&&s| s == text)
            .expect("known DecodeError");
        return Err(DecodeError(label));
    }
    Ok(T::read(&w, w[1]))
}
pub fn examples() -> Vec<Reply> {
    let mut w = vec![0; 4096];
    (0..)
        .map_while(|i| match k::gd_example(&mut w, i, 2, true).unwrap() {
            0 => Some(Reply::read(&w, w[w[1] as usize + 1])),
            12 => None,
            other => panic!("example {other}"),
        })
        .collect()
}
pub fn schema(reply: bool) -> String {
    let mut dst = vec![0; 20000];
    let n = k::gd_schema(&mut dst, reply).unwrap();
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
pub fn corpus() -> String {
    let mut dst = vec![0; 200000];
    let n = k::gd_corpus(&mut vec![0; 32768], &mut vec![0; 32768], &mut dst).unwrap();
    assert!(n > 0);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
