mod k { include!(env!("BINDINGS")); }
#[derive(Clone,Copy)]
enum ColdEntries { Automatic, Full, CompareDeferred }
include!(env!("PRIVATE_POLICY"));
include!(env!("PRIVATE_ROOT"));

fn main() {
    for flags in 0..256u32 {
        let f=|i|flags&(1u32<<i)!=0u32;
        assert_eq!(k::web_publication_cover(f(0),f(1),f(2),f(3),f(4),f(5),f(6),f(7)).unwrap(),cover(flags));
        assert_eq!(k::web_publication_fallback(f(0),f(1),f(2),f(3)).unwrap(),fallback(flags));
    }
    for root in ["x","_","-","1","🌉",""] {
        assert_eq!(k::web_publication_admit(true,true,root.as_bytes()).unwrap(),if valid_root(root){0}else{2});
    }
    let mut dst=[0;512];
    let reason="blocked (site)";
    let expected:String=include!(env!("PRIVATE_WARNING"));
    let n=k::web_publication_warning(1,b"blocked",b"site",&mut dst).unwrap();
    assert_eq!(n,expected.len() as i64);
    assert_eq!(&dst[..n as usize],expected.as_bytes());
    struct Span { line:u64, col:u64 }
    struct Warning { id:&'static str, message:&'static str, span:Span }
    let entry=std::path::Path::new("path/layout.contract");
    let w=Warning{id:"lower-width-padding",message:"detail",span:Span{line:12,col:7}};
    let expected:String=include!(env!("PRIVATE_LAYOUT"));
    let n=k::web_publication_layout_warning(b"layout.contract",w.id.as_bytes(),
        w.message.as_bytes(),w.span.line,w.span.col,&mut dst).unwrap();
    assert_eq!(n,expected.len() as i64);
    assert_eq!(&dst[..n as usize],expected.as_bytes());
}
