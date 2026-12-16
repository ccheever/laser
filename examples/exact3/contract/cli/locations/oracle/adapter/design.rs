// The native parser owns token order, conditional flags and wire offsets.
struct LocDesign {
    data: Vec<u8>,
    fields: Vec<u32>,
}
impl LocDesign {
    fn parse(home: Option<&str>, text: &str, app: bool) -> Result<Self, String> {
        let mut lines = vec![0; crate::map::loc_capacity(6 * (text.len() + 1))];
        let mut words = vec![0; crate::map::loc_capacity(text.len() + 1)];
        let mut size = crate::map::loc_capacity(128 + text.len() * 2);
        loop {
            let mut tmp = vec![0; size];
            let mut data = vec![0; size];
            let mut fields = vec![0; size / 2];
            let n = cli_k::cli_loc_design(
                home.unwrap_or_default().as_bytes(),
                text.as_bytes(),
                app,
                &mut lines,
                &mut words,
                &mut tmp,
                &mut data,
                &mut fields,
            )
            .unwrap();
            if n == -1 {
                size = crate::map::loc_grow(size);
                continue;
            }
            if n == -16 {
                return Err(String::from_utf8(tmp[..fields[0] as usize].to_vec()).unwrap());
            }
            if n < 0 {
                return Err(loc_error(n));
            }
            fields.truncate(n as usize * 8);
            return Ok(Self { data, fields });
        }
    }
}
