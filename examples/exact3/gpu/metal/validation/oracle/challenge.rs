type DepthLoad = ColorLoad;
struct View;
impl View {
    fn attachment(&self, _: &u32) -> Result<&TextureDesc,String> {
        Ok(&TextureDesc {usage:TextureUsage(8), layers:0})
    }
    fn texture(&self, _: &u32) -> Result<&TextureDesc,String> { self.attachment(&0) }
}

fn verify() -> Result<(),String> {
    let d = &TextureDesc {usage:TextureUsage(8),layers:0};
    let levels=1;
    let a = Attachment {load:ColorLoad::Clear(0),store:Store::Discard};
    let view=View;
    let resolve=0;
    let texture=&0;
    let r=Rect {x:0,y:0,width:1,height:1};
    let size=Size {width:1,height:1};
    let t = Checks {indexed:None,vertices:[None;16],max_threads:[4,5,6],max_total_threads:60};
    let variant=Variant {held:true,reflection:Reflection {entries:vec![Entry {stage:Stages::Vertex,name:"main".into()}]}};
    let entries=[Binding {binding:3,resource:BindingResource::Buffer(0,0,1)}];
    let p=PipelineDesc {vertices:vec![]};
    let digest = [255; 32];
    let shaders: BTreeMap<_, _> = (17..=19).map(|i| ((ShaderKey([i; 32]), digest), i)).collect();
    // CHECKS
    Ok(())
}
