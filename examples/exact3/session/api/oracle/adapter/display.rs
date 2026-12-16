fn render<T: Serialize>(v: &T, f: &mut Formatter<'_>) -> fmt::Result {
    let src = serde_json::to_vec(v).map_err(|_| fmt::Error)?;
    let dst = crate::encode::<T>(&src, false, true).map_err(|_| fmt::Error)?;
    f.write_str(std::str::from_utf8(&dst).map_err(|_| fmt::Error)?)
}
macro_rules! display {
    ($ty:ty) => {
        impl Display for $ty {
            fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
                render(self, f)
            }
        }
    };
}
display!(Input);
display!(Handler);
display!(Written);
display!(Commit);
display!(Recorded);
display!(Cited);
display!(Why);
impl Cited {
    pub fn of(t: &Recorded) -> Self {
        let src = serde_json::to_vec(t).unwrap();
        let mut dst = vec![0; src.len()];
        let n = crate::k::sa_cite(&src, &mut dst).unwrap();
        serde_json::from_slice(&dst[..usize::try_from(n).unwrap()]).unwrap()
    }
}
