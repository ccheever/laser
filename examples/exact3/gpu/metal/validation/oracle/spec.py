link=True
def source(root):
    s=(root/"src/validate.rs").read_text()
    def piece(a,b):
        i=s.index(a)
        return s[i:s.index(b,i)]
    return (piece("fn require(", "impl<'a, F:")+
            "impl Checks {"+piece("    fn draw_bounds(","#[cfg(all(test, any(target_os")+
            "impl Checks { fn threads(&self,wx:u32,wy:u32,wz:u32)->Result<(),String>{"+
            piece("let total = u64::from(wx)","let groups = view.layout")+ "Ok(())}}"+
            "fn clip(r: Rect,size: Size)->Result<(),String>{"+
            piece("require(\n                        r.x.checked_add", "                }\n            }\n            Draw(")+"Ok(())}"+
            "fn attachment(d:&TextureDesc,a:Attachment)->Result<(),String>{"+
            piece("require(\n                        !is_transient(d)", "                    if let Some(resolve)")+
            "Ok(())}"+
            "fn stage_case(variant:&Variant, kind:Stages)->Result<&Entry,String>{"+
            piece("let entry = |name: &str, stage|", "let vertex = entry(")+
            'entry("main",kind)}'+
            "fn sufficient(entries:&[Binding],binding:u32,minimum:u64)->bool{"+
            piece("entries.iter().any(|entry| entry.binding", ',\n                    "shader binding too small')+"}"+
            "fn compute_sufficient(entries:&[Binding],binding:u32,minimum:u64)->bool{"+
            piece("entries.iter().any(|entry| {", ',\n                    "compute shader binding too small')+"}")
faults=[("levels==1","levels==2"),("clear and discard","clear or discard"),
        ("<=as_u64(width)","<as_u64(width)"),("x>a","x>=a"),
        ("<=cap/as_u64(z)","<cap/as_u64(z)"),("bytes>size","bytes>=size"),
        ("width>room-offset","width>=room-offset"),("last=as_u64(instances)","last=as_u64(end)")]
faults += [("rows.len/4", "rows.len/5")]

extra_faults=[("gm_preflight.lsrk",a,b) for a,b in [
    ("if held:", "if not held:"), ("if not vertex:", "if vertex:"),
    ("if reflected:", "if not reflected:"), ("size>=minimum", "size>minimum"),
    ("and buffer and", "and not buffer and"), ("binding==actual","binding!=actual")]]

from ownership import check as ownership
