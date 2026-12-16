use crate::{Span,SyntaxError};
use format_ffi as k;
#[derive(Default)]
pub(crate) struct Boundaries(Vec<u32>);
impl Boundaries {
    pub(crate) fn mark(&mut self,output:usize,input:usize){
        let n=(self.0.len()/2).try_into().unwrap();
        self.0.resize(self.0.len()+2,0);
        assert_ne!(k::cs_fmt_mark(&mut self.0,n,output.try_into().unwrap(),input.try_into().unwrap()).unwrap(),u32::MAX);
    }
    pub(crate) fn restore_errors(&self,src:&str,dst:&str,errors:&mut [SyntaxError]){
        let mut spans=locations(errors);
        assert!(k::cs_fmt_restore(src.as_bytes(),dst.as_bytes(),&self.0,(self.0.len()/2).try_into().unwrap(),&mut spans).unwrap());
        apply(errors,&spans);
    }
}
fn locations(errors:&[SyntaxError])->Vec<u32>{
    errors.iter().flat_map(|e|{let s=e.span;[s.line,s.col,s.end_col,s.source_id,0]}).collect()
}
fn apply(errors:&mut [SyntaxError],spans:&[u32]){
    for (e,a) in errors.iter_mut().zip(spans.chunks_exact(5)){
        e.span=Span::at(a[0],a[1],a[2],a[3])
    }
}
type Rewrite=fn(&[u8],&mut [u8],&mut [u32],&mut [u32],&mut [u32],&mut [u32])->Result<k::CsResult,k::LaserError>;
fn pass(src:&str,f:Rewrite,log:bool)->(String,Vec<u32>){
    let limit=u32::MAX as usize;
    let mut n=(src.len()+16).min(limit);
    loop{
        let mut dst=vec![0;(2*n).min(limit)];
        let mut marks=vec![0;if log{(6*n).min(limit)}else{0}];
        let r=f(src.as_bytes(),&mut dst,&mut marks,&mut vec![0;(5*n).min(limit)],&mut vec![0;n],&mut vec![0;n]).unwrap();
        if r.status!=u32::MAX{
            marks.truncate(2*r.status as usize);
            dst.truncate(r.value as usize);
            return (String::from_utf8(dst).unwrap(),marks)
        }
        assert!(n<limit);
        n=(2*n).min(limit);
    }
}
pub(crate) fn rewrite_legacy(src:&str)->String{
    let (middle,_)=pass(src,k::cs_fmt_tokens,false);
    pass(&middle,k::cs_fmt_blocks,false).0
}
pub(crate) fn authored_errors(src:&str,errors:&mut [SyntaxError]){
    let (middle,t)=pass(src,k::cs_fmt_tokens,true);
    let (dst,b)=pass(&middle,k::cs_fmt_blocks,true);
    let mut spans=locations(errors);
    assert!(k::cs_fmt_authored_errors(src.as_bytes(),middle.as_bytes(),dst.as_bytes(),&t,&b,&mut spans).unwrap());
    apply(errors,&spans)
}
