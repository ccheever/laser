fn render<T: Serialize>(v: &T, f: &mut Formatter<'_>, kind: u32) -> fmt::Result {
    let src = serde_json::to_vec(v).map_err(|_| fmt::Error)?;
    let s = crate::wire::<T>(&src).map_err(|_| fmt::Error)?;
    let mut row = vec![
        0;
        s.len()
            .checked_mul(3)
            .and_then(|n| n.checked_add(64))
            .ok_or(fmt::Error)?
    ];
    let mut dst = vec![0; s.len() + 128];
    loop {
        let n = crate::k::sa_render(kind, &s, &mut row, &mut dst).map_err(|_| fmt::Error)?;
        if n == -1 {
            dst.resize(dst.len().checked_mul(2).ok_or(fmt::Error)?, 0);
            continue;
        }
        let count = usize::try_from(n).map_err(|_| fmt::Error)?;
        return f.write_str(std::str::from_utf8(&dst[..count]).map_err(|_| fmt::Error)?);
    }
}
macro_rules! display {
    ($ty:ty,$kind:expr) => {
        impl Display for $ty {
            fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
                render(self, f, $kind)
            }
        }
    };
}
display!(Input, 0);
display!(Handler, 1);
display!(Written, 2);
display!(Commit, 3);
display!(Recorded, 4);
display!(Cited, 5);
display!(Why, 6);
impl Cited {
    pub fn of(t: &Recorded) -> Self {
        let src = serde_json::to_vec(t).unwrap();
        let mut dst = vec![0; src.len()];
        let n = crate::k::sa_cite(&src, &mut dst).unwrap();
        serde_json::from_slice(&dst[..usize::try_from(n).unwrap()]).unwrap()
    }
}
