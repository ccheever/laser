#[cfg(not(exact_baked_shaders))]
impl Shader {
    fn build(name: &'static str, text: &str, timed: bool) -> Self {
        // Each call writes a complete header plus a raw byte slice.
        // Keep only the first header. A scalar may cross the slice boundary.
        const PART: usize = 64 * 1024;
        let prefix = usize::try_from(crate::rc_native::rc_assemble(&[], timed, &mut []).unwrap()).unwrap();
        let mut buf = Vec::with_capacity(prefix.checked_add(text.len()).unwrap());
        let (first, rest) = text.as_bytes().split_at(text.len().min(PART));
        buf.resize(prefix + first.len(), 0);
        let written = crate::rc_native::rc_assemble(first, timed, &mut buf).unwrap();
        assert_eq!(usize::try_from(written).unwrap(), buf.len());
        if !rest.is_empty() {
            let mut scratch = vec![0; prefix + PART];
            for part in rest.chunks(PART) {
                let out = &mut scratch[..prefix + part.len()];
                let written = crate::rc_native::rc_assemble(part, timed, out).unwrap();
                assert_eq!(usize::try_from(written).unwrap(), out.len());
                buf.extend_from_slice(&out[prefix..]);
            }
        }
        Self { name, text: String::from_utf8(buf).unwrap() }
    }
    pub fn assemble(name:&'static str,text:&str)->Self{Self::build(name,text,false)}
    pub fn assemble_with_time(name:&'static str,text:&str)->Self{Self::build(name,text,true)}
    pub fn line(&self,whole:usize)->usize{usize::try_from(crate::rc_native::rc_shader_line(whole.try_into().unwrap()).unwrap()).unwrap()}
}
