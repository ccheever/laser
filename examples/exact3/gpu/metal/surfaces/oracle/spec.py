def source(root):
    surf,window,host=[(root/("src/"+name+".rs")).read_text() for name in ("surface","window","host")]
    def part(s,a,b):
        i=s.index(a)
        return s[i:s.index(b,i)]
    import os,shutil
    from pathlib import Path
    work=Path(os.environ["TMPDIR"])
    shutil.copyfile("oracle/trace.rs",work/"trace.rs")
    (work/"trace_original.rs").write_text(
        part(surf,"#[derive(Clone, Debug)]\npub struct CapturedFrame","#[derive(Clone, Copy, Debug)]").replace("#[cfg(exact_world_snapshot)]","")+
        part(surf,"fn layer_change(","pub(super) fn size_view_layer")+
        "impl Device {"+part(window,"pub fn attach_window(","    /// Holds the surface")+"}")
    return ("impl HostLayer {"+part(host,"pub fn release(self)", "thread_local!")+
            "impl Device {"+part(host,"pub fn attach_host_layer(","        self.attach_layer(")+"Ok(())}}"+
            part(host,"thread_local! {","impl MetalDevice {")+
            "impl Session {"+part(window,"pub fn unseen(","impl MetalDevice {")+
            "impl Surface {fn admit(&self, config:Config, layer:Layer,surface:u32)->Result<(),String>{"+
            part(surf,"if self.layers.contains_key","        let claim = layer.claim()")+"Ok(())}"+
            part(surf,"pub(super) fn visible(", "pub(super) fn drawable_known_missing")+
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

faults += [
    ("if exists: return 1", "if exists: return 2"),
    ("tag!=6", "tag!=7"),
    ("return layer==other","return layer!=other"),
    ("if width==0 or height==0: return 0","if width==0 and height==0: return 0"),
    ("source==1 and supplied","source==1 or supplied"),
    ("return pacing==0","return pacing!=0"),
    ("observed!=expected","observed==expected"),
    ("if pacing==1: return 1","if pacing==1: return 0"),
    ("if not orphaned: return 2","if not orphaned: return 0"),
    ("if result==1: return 2","if result==1: return 1"),
    ("ticket or log","ticket and log"),
    ("count==600","count==599"),
    ("enabled and probe","enabled or probe"),
    ("generation=generation+1","generation=generation+0"),
    ("request.ticket!=reply.ticket","request.ticket==reply.ticket"),
    ("op==11 and not ok","op==11 and ok"),
    ("op==23 and not ok","op==23 and ok"),
    ("if value==1: return 0","if value==0: return 0"),
    ("op==41 and not ok","op==41 and ok"),
    ("if first!=1: return 0","if first==1: return 0"),
    ("if (second&1)!=0","if (second&1)==0"),
    ("if second!=0: return 63","if second!=0: return 64"),
    ("restore_ok: ok","restore_ok: true"),
    ("hosted and source==2","hosted or source==2"),
]
