#[derive(Clone, Debug, Default)]
pub struct PackFilter<'a> {
    pub locales: Option<&'a [&'a str]>,
    pub calendars: Option<&'a [&'a str]>,
}
fn build(f: &PackFilter, coll: bool) -> Result<Vec<u8>, String> {
    let mut keep = [0; 1024];
    k::jp_add(b"und", &mut keep).unwrap();
    for tag in f.locales.unwrap_or_default() {
        let code = k::jp_add(tag.as_bytes(), &mut keep).unwrap();
        if code != 0 {
            let why = [
                "",
                "The given language subtag is invalid",
                "Invalid subtag",
                "Invalid extension",
                "Duplicated extension",
                "insufficient storage",
            ][code as usize];
            return Err(format!("invalid app.json locale `{tag}`: {why}"));
        }
    }
    let mask = f.calendars.map_or(u32::MAX, |names| {
        names
            .iter()
            .fold(0, |mask, s| mask | k::jp_calendar(s.as_bytes()).unwrap())
    });
    let mut bytes = vec![0; 2 << 20];
    let len = k::jp_build(coll, f.locales.is_none(), mask, &keep, &mut bytes).unwrap();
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
