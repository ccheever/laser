#[cfg(not(exact_baked_shaders))]
impl Shader {
    fn build(name:&'static str,text:&str,timed:bool)->Self{
        let n=crate::rc_native::rc_assemble(text.as_bytes(),timed,&mut []).unwrap() as usize;
        let mut buf=vec![0;n];
        assert_eq!(crate::rc_native::rc_assemble(text.as_bytes(),timed,&mut buf).unwrap() as usize,n);
        Self{name,text:String::from_utf8(buf).unwrap()}
    }
    pub fn assemble(name:&'static str,text:&str)->Self{Self::build(name,text,false)}
    pub fn assemble_with_time(name:&'static str,text:&str)->Self{Self::build(name,text,true)}
    pub fn line(&self,whole:usize)->usize{crate::rc_native::rc_shader_line(whole as u64).unwrap() as usize}
}
