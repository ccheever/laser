use exact_layout::AuthoredPercentage;

// The pinned public API exposes the three stored words through Debug.
pub fn percent(p: AuthoredPercentage) -> [u32; 3] {
    let s = format!("{p:?}");
    let v: Vec<_> = s
        .split(": ")
        .skip(1)
        .map(|x| x.split([',', ' ']).next().unwrap().parse::<i64>().unwrap() as u32)
        .collect();
    v.try_into().unwrap()
}
