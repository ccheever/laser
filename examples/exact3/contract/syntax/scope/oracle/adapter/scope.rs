impl Kind {
    /// Diagnostic spelling returned by the scope pass.
    pub fn what(self)->&'static str {
        static WORDS:[std::sync::OnceLock<String>;7]=[const{std::sync::OnceLock::new()};7];
        let mut word=[0;32];
        let n=scope_ffi::cs_scope_what(self as u32,&mut word).unwrap();
        let text=std::str::from_utf8(&word[..n as usize]).unwrap();
        let value=WORDS[self as usize].get_or_init(||text.to_owned());
        assert_eq!(text,value);
        value
    }
}
impl Scope {
    /// Resolve an unseen declaration.
    pub fn elsewhere(&self,kind:Kind,name:&str)->Option<&Elsewhere>{
        crate::sc_bridge::elsewhere(self,kind,name)
    }
    /// Resolve an unseen shape.
    pub fn foreign_shape(&self,name:&str)->Option<&str>{
        crate::sc_bridge::foreign_shape(self,name)
    }
}
/// Rescope a syntax file.
pub fn rescope(file:&mut File,scope:&Scope)->Result<(),SyntaxError>{
    crate::sc_bridge::rewrite(file,scope)
}
fn names(file:&File,index:usize)->HashSet<String>{
    std::mem::take(&mut crate::sc_bridge::collect(file,false,|_|{})[index])
}
/// Local bindings.
pub fn bindings(file:&mut File)->HashSet<String>{names(file,0)}
/// Call names.
pub fn calls(file:&mut File)->HashSet<String>{names(file,2)}
/// Data sources.
pub fn sources(file:&mut File)->HashSet<String>{names(file,3)}
/// Named types.
pub fn type_names(file:&mut File)->HashSet<String>{names(file,4)}
/// Sources in one component.
pub fn component_sources(component:&mut Component)->HashSet<String>{
    component_sources_with_commands(component,|_|{})
}
/// Sources and command visits.
pub fn component_sources_with_commands(component:&mut Component,command:impl FnMut(&str))->HashSet<String>{
    std::mem::take(&mut crate::sc_bridge::collect(component,false,command)[3])
}
