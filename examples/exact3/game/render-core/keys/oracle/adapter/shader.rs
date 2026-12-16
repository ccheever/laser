#[cfg(not(exact_baked_shaders))]
impl Shader {
    fn build(name:&'static str,text:&str,timed:bool)->Self{
        let n=crate::rc_native::rc_assemble(text.as_bytes(),timed,&mut []).unwrap();
        let n=u32::try_from(n).expect("assembled shader exceeds the portable storage limit");
        let mut buf=vec![0;usize::try_from(n).unwrap()];
        assert_eq!(crate::rc_native::rc_assemble(text.as_bytes(),timed,&mut buf).unwrap(),u64::from(n));
        Self{name,text:String::from_utf8(buf).unwrap()}
    }
    pub fn assemble(name:&'static str,text:&str)->Self{Self::build(name,text,false)}
    pub fn assemble_with_time(name:&'static str,text:&str)->Self{Self::build(name,text,true)}
    pub fn line(&self,whole:usize)->usize{usize::try_from(crate::rc_native::rc_shader_line(whole.try_into().unwrap()).unwrap()).unwrap()}
}
