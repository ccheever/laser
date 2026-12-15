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
            "Ok(())}")
faults=[("levels==1","levels==2"),("clear and discard","clear or discard"),
        ("<=as_u64(width)","<as_u64(width)"),("x>a","x>=a"),
        ("<=cap/as_u64(z)","<cap/as_u64(z)"),("bytes>size","bytes>=size"),
        ("width>room-offset","width>=room-offset"),("last=as_u64(instances)","last=as_u64(end)")]
faults += [("rows.len/4", "rows.len/5")]
