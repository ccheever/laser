#[derive(Clone, Debug, Default)]
pub struct PackFilter<'a> {
    pub locales: Option<&'a [&'a str]>,
    pub calendars: Option<&'a [&'a str]>,
}
fn abi_error(error: k::LaserError) -> String {
    format!("pack ABI error {error:?}")
}
fn build(f: &PackFilter, coll: bool) -> Result<Vec<u8>, String> {
    let mut keep = vec![0; k::jp_workspace(coll, 0).map_err(abi_error)? as usize];
    let mut mask = k::jp_start(&mut keep, f.calendars.is_some()).map_err(abi_error)?;
    for tag in f.locales.unwrap_or_default() {
        let code = k::jp_add(tag.as_bytes(), &mut keep).map_err(abi_error)?;
        if code != 0 {
            let mut msg = vec![0; tag.len() + 96];
            let len =
                k::jp_locale_error(false, tag.as_bytes(), code, &mut msg).map_err(abi_error)?;
            msg.truncate(len as usize);
            return Err(String::from_utf8_lossy(&msg).into_owned());
        }
    }
    for name in f.calendars.unwrap_or_default() {
        mask = k::jp_select(mask, name.as_bytes()).map_err(abi_error)?;
    }
    let slots = k::jp_workspace(coll, 1).map_err(abi_error)? as usize;
    let mut bytes = vec![0; k::jp_workspace(coll, 2).map_err(abi_error)? as usize];
    let len = k::jp_build(
        coll,
        f.locales.is_none(),
        mask,
        &keep,
        &mut vec![0; slots],
        &mut vec![0; slots * 2],
        &mut bytes,
    )
    .map_err(abi_error)?;
    if len == 0 || len as usize > bytes.len() {
        return Err("provider workspace bound violated".into());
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
