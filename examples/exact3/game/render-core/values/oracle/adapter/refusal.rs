impl fmt::Display for VertexFormats<'_>{
    fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{
        f.write_str("[")?;
        for (i,format) in self.0.iter().enumerate(){
            if i!=0{f.write_str(", ")?;}
            let mut buf=[0;9];
            let n=crate::rc_native::rc_layout(*format as u32,&mut buf).unwrap() as usize;
            f.write_str(std::str::from_utf8(&buf[..n]).unwrap())?;
        }
        f.write_str("]")
    }
}
impl From<VertexFormats<'_>> for Argument{
    fn from(v:VertexFormats<'_>)->Self{
        Self::Formats(v.0.iter().map(|f|*f as u8).collect())
    }
}
fn static_name(sampled:bool,tag:u32)->&'static str{
    static NAMES:[std::sync::OnceLock<String>;4]=[const{std::sync::OnceLock::new()};4];
    NAMES[(sampled as usize)*2+tag as usize].get_or_init(||{
        let mut buf=[0;9];
        let n=crate::rc_native::rc_refusal_name(sampled,tag,&mut buf).unwrap() as usize;
        String::from_utf8(buf[..n].to_vec()).unwrap()
    })
}
pub(crate) fn role_name(role:crate::Role)->&'static str{static_name(false,role as u32)}
pub(crate) fn sampled_name(kind:crate::Sampled)->&'static str{static_name(true,kind as u32)}
