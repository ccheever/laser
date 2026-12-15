"""Route the reexport-only test cases through K in the disposable dependency.
Store still owns its typed pages and supplies the general Shape renderer."""
from pathlib import Path

def install(original, dest):
    stock=original/'game/store/src'
    src=dest/'game/store/src'
    (src/'lib.rs').write_text((stock/'lib.rs').read_text()+'''
#[allow(unsafe_code, unused_imports, dead_code)]
mod projection {
    #[link(name="projection", kind="static")]
    extern "C" {}
    include!(env!("PROJECTION_ABI"));
}
#[allow(unsafe_code, unused_imports, dead_code)]
mod pages_abi {
    #[link(name="pages", kind="static")]
    extern "C" {}
    include!(env!("PAGES_ABI"));
}
''')
    s=(stock/'paged.rs').read_text()
    i=s.index('                        if present[0] != present[1]')
    j=s.index('                            (self.visit)',i)
    s=s[:i]+'''                        let (a,b)=(self.bytes[0].as_bytes(),self.bytes[1].as_bytes());
                        let changed=if (a.len()==4 || !present[0]) && (b.len()==4 || !present[1]){
                            crate::projection::gc_pages_vector_diff(a,b).unwrap()!=u32::MAX
                        }else{
                            present[0]!=present[1] || crate::pages_abi::gc_pages_changed(
                                crate::pages_abi::gc_pages_control(false).unwrap(),a,b).unwrap()
                        };
                        if changed {
'''+s[j:]
    i=s.index('        let mut first = None;',s.index('pub fn first_difference('))
    j=s.index('    }\n    #[cfg',i)
    s=s[:i]+'''        let mut first = u32::MAX;
        self.differing_rows(other,|i|first=crate::pages_abi::gc_pages_first(first,i).unwrap());
        (first!=u32::MAX).then_some(first)
'''+s[j:]
    (src/'paged.rs').write_text(s)
    s=(stock/'paged_difference.rs').read_text()
    i=s.index('    let Some(value) = value else',s.index('pub fn paged_text'))
    j=s.index('        .render(',i)
    s=s[:i]+'''    use exact_game_data::Shape;
    let mut dst=[0u8;64];
    let Some(value)=value else {
        let n=crate::projection::gc_pages_display(&[],&mut dst).unwrap();
        return String::from_utf8(dst[..n as usize].to_vec()).unwrap();
    };
    let bytes=exact_game_data::encode(value);
    let shape=T::shape();
    if matches!(&shape,Shape::F32) || matches!(&shape,Shape::Array(t,2) if **t==Shape::F32) {
        let n=crate::projection::gc_pages_display(&bytes,&mut dst).unwrap();
        if n>0 { return String::from_utf8(dst[..n as usize].to_vec()).unwrap(); }
    }
    let mut text=String::new();
    shape
'''+s[j:]
    (src/'paged_difference.rs').write_text(s)
