def source(root):
    surf,window,host=[(root/("src/"+name+".rs")).read_text() for name in ("surface","window","host")]
    def part(s,a,b):
        i=s.index(a)
        return s[i:s.index(b,i)]
    return ("impl HostLayer {"+part(host,"pub fn release(self)", "thread_local!")+
            "impl Device {"+part(host,"pub fn attach_host_layer(","        self.attach_layer(")+"Ok(())}}"+
            part(host,"thread_local! {","impl MetalDevice {")+
            "impl Session {"+part(window,"pub fn unseen(","impl MetalDevice {")+
            "impl Surface {"+part(surf,"pub(super) fn visible(", "pub(super) fn drawable_known_missing")+
            part(surf,"pub(super) fn check_extent(","    /// Applies the host")+
            "fn present(&self,desc:&Desc)->Result<(),String>{let layer=self;"+
            surf[surf.index("let converted = desc.format"):].split("        Ok(())")[0]+"Ok(())}"+
            "fn check(&mut self,layer:u32,texture:Texture,any_extent:bool)->Result<Option<()>,String>{"+
            part(surf,"if layer != self.layer.pointer()","        if texture.pixelFormat()")+"Ok(Some(()))}}")
faults=[("width<=maximum","width<maximum"),("enabled and w!=0","enabled or w!=0"),
        ("source==0","source==1"),("misses[0]>4","misses[0]>=4"),
        ("if not console","if console"),("host and main","host or main")]
faults += [("if host: state[1]=1", "if host: state[1]=2")]

faults += [("session and not exclusive","session or not exclusive"), ("return main","return not main"), ("device!=other_device","device==other_device")]
