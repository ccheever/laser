#[derive(Clone, Debug, Default)]
pub struct PackFilter<'a> {
    pub locales: Option<&'a [&'a str]>,
    pub calendars: Option<&'a [&'a str]>,
}
fn build(f: &PackFilter, coll: bool) -> Result<Vec<u8>, String> {
    let mut keep = [0; 1024];
    let mut mask = k::jp_start(&mut keep, f.calendars.is_some()).unwrap();
    for tag in f.locales.unwrap_or_default() {
        let code = k::jp_add(tag.as_bytes(), &mut keep).unwrap();
        if code != 0 {
            let mut msg = vec![0; tag.len() + 96];
            let len = k::jp_locale_error(false, tag.as_bytes(), code, &mut msg).unwrap();
            msg.truncate(len as usize);
            return Err(String::from_utf8(msg).unwrap());
        }
    }
    for name in f.calendars.unwrap_or_default() {
        mask = k::jp_select(mask, name.as_bytes()).unwrap();
    }
    let mut bytes = vec![0; 2 << 20];
    let len = k::jp_build(
        coll,
        f.locales.is_none(),
        mask,
        &keep,
        &mut vec![0; 10000],
        &mut vec![0; 10000],
        &mut bytes,
    )
    .unwrap();
    if len == 0 {
        return Err("insufficient pack storage".into());
    }
    bytes.truncate(len as usize);
    Ok(bytes)
}
pub fn pack_base(f: &PackFilter) -> Result<Vec<u8>, String> {
    build(f, false)
}
pub fn pack_collator(locales: Option<&[&str]>) -> Result<Vec<u8>, String> {
    build(
        &PackFilter {
            locales,
            calendars: None,
        },
        true,
    )
}
