use super::{BuildInput, BuildRecord, BuildStatus};
fn field(b: &mut Vec<u8>, s: &str) {
    b.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    b.extend(s.as_bytes());
}
fn option<T>(b: &mut Vec<u8>, s: Option<T>, f: impl FnOnce(&mut Vec<u8>, T)) {
    b.push(s.is_some() as u8);
    if let Some(value) = s {
        f(b, value)
    }
}
pub fn input(b: &mut Vec<u8>, v: &BuildInput) {
    field(b, &v.file);
    option(b, v.range, |b, r| {
        for n in r {
            b.extend(n.to_le_bytes())
        }
    });
}
pub fn pack(v: &BuildRecord) -> Vec<u8> {
    let mut b = vec![];
    b.extend(u32::try_from(v.steps.len()).unwrap().to_le_bytes());
    for step in &v.steps {
        b.push((step.status == BuildStatus::Rebuilt) as u8)
    }
    field(&mut b, &v.target);
    field(&mut b, &v.key);
    option(&mut b, v.previous_key.as_deref(), field);
    #[cfg(target_os = "ios")]
    b.push(0);
    #[cfg(not(target_os = "ios"))]
    option(&mut b, v.publication.as_ref(), |b, p| {
        b.extend((u32::try_from(p.selection.len()).expect("K length exceeds u32")).to_le_bytes());
        for (name, value) in &p.selection {
            field(b, name);
            field(b, value)
        }
        field(b, &p.cache_key);
        b.extend(p.bundle_bytes.to_le_bytes());
        b.extend(p.executable_bytes.to_le_bytes());
        b.push(p.open_reused.map_or(0, |x| 1 + x as u8));
        b.push(p.reinstalled as u8);
        option(b, p.plan_replaced_in_place.as_ref(), input);
        option(b, p.live_plan_revision, |b, n| b.extend(n.to_le_bytes()));
    });
    for s in &v.steps {
        field(&mut b, &s.name);
        #[cfg(target_os = "ios")]
        b.push(0);
        #[cfg(not(target_os = "ios"))]
        option(&mut b, s.reason.as_deref(), field);
        b.extend((u32::try_from(s.inputs.len()).expect("K length exceeds u32")).to_le_bytes());
        for i in &s.inputs {
            input(&mut b, i)
        }
        option(&mut b, s.elapsed_ms(), |b, n| b.extend(n.to_le_bytes()));
    }
    b
}
