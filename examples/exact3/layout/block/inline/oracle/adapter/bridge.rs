pub(super) fn issue(a:In)->Out{
    let bytes=a.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>();
    let mut v=[0;16];
    assert!(lb_native::lb_inline_call(&bytes,&mut v).unwrap());
    v
}
fn u(v:u32)->U{U::from_raw(v as i32)}
pub(super) trait Key:Copy{fn pair(self)->(u32,u32);}
impl Key for NodeKey{fn pair(self)->(u32,u32){(self.index,self.generation)}}
impl Key for usize{fn pair(self)->(u32,u32){(self as u32,0)}}
// External values stay typed. K owns node and style membership,
// collision chains, offsets, overwrite and table expansion.
pub(super) struct Entries<K,V>{keys:Vec<u32>,values:Vec<V>,k:core::marker::PhantomData<K>}
impl<K,V>Default for Entries<K,V>{
    fn default()->Self{Self{keys:vec![],values:vec![],k:core::marker::PhantomData}}
}
impl<K:Key,V>Entries<K,V>{
    fn new()->Self{Self::default()}
    fn len(&self)->usize{self.values.len()}
    fn is_empty(&self)->bool{self.values.is_empty()}
    fn reserve(&mut self,n:usize){self.values.reserve(n);}
    fn offset(&self,k:K)->Option<usize>{
        let (x,y)=k.pair();
        let p=lb_native::lb_line_find(x,y,&self.keys).unwrap();
        (p!=0).then(||self.keys[p as usize] as usize)
    }
    pub(super) fn get(&self,k:&K)->Option<&V>{self.offset(*k).map(|i|&self.values[i])}
    pub(super) fn contains_key(&self,k:&K)->bool{self.offset(*k).is_some()}
    fn insert(&mut self,k:K,v:V){
        if let Some(i)=self.offset(k){self.values[i]=v;return}
        let (x,y)=k.pair();
        loop{
            match lb_native::lb_line_put(x,y,self.len() as u32,0,&mut self.keys).unwrap(){
                0=>{self.values.push(v);return},
                u32::MAX=>panic!("node table too long"),
                n=>self.keys.resize(n as usize,0),
            }
        }
    }
    pub(super) fn slot(&mut self,k:K)->&mut V where V:Default{
        if self.offset(k).is_none(){self.insert(k,V::default())}
        let i=self.offset(k).unwrap();&mut self.values[i]
    }
}
fn baseline(style:&TextStyle)->TextStyle{
    TextStyle{vertical_align:VerticalAlign::Baseline,..style.clone()}
}
fn start(f:&mut MeasuredBlockFrame,ctx:&StepContext<'_>,text:Option<NodeKey>)->Paragraph{
    let d=issue(init_row(f,text));
    f.inline_run_index=d[2];f.own_text=false;f.phase=Phase::Inline;
    let mut p=Paragraph::new(ctx,point(f.metrics.start.x,u(d[0])),text,d);
    if d[3]!=0{
        p.leading_float_run=core::mem::take(&mut f.float_run);
        p.leading_float_peak=core::mem::take(&mut f.float_run_peak);
    }
    p
}
pub(crate) fn paragraph(f:&mut MeasuredBlockFrame,ctx:&StepContext<'_>,text:Option<NodeKey>){
    f.paragraph=Some(Box::new(start(f,ctx,text)));
}
struct ClampedParagraph(Paragraph,core::num::NonZeroU32);
pub(crate) fn clamped_paragraph(f:&mut MeasuredBlockFrame,ctx:&StepContext<'_>,text:Option<NodeKey>){
    let p=start(f,ctx,text);
    let limit=ctx.tree.paragraph_limit(ctx.node);
    let d=issue(packet(&[23,0,0,0,0,0,0,0,limit.is_some() as u32]));
    f.paragraph=Some(if d[5]!=0{Box::new(ClampedParagraph(p,limit.unwrap()))}else{Box::new(p)});
}
impl InlinePhase for ClampedParagraph{
    fn step(&mut self,f:&mut MeasuredBlockFrame,ctx:&StepContext<'_>,b:&mut Budget,scan:&mut ScanText<'_>)->InlineStep{
        let p=&mut self.0;
        let d=issue(packet(&[23,0,0,0,0,p.emit.is_some() as u32,p.committed as u32,self.1.get()]));
        if d[4]!=0{p.finish_pass(f,ctx)}else{p.step(f,ctx,b,scan)}
    }
}
impl InlinePhase for Paragraph{
    fn step(&mut self,f:&mut MeasuredBlockFrame,ctx:&StepContext<'_>,b:&mut Budget,scan:&mut ScanText<'_>)->InlineStep{
        Paragraph::step(self,f,ctx,b,scan)
    }
}
fn culled(ctx:&StepContext<'_>,n:NodeKey,pad:LayoutSides,m:LayoutSides)->bool{
    if issue(cull_parent(ctx.tree.style(n),pad,m))[0]==0{return false}
    for &child in ctx.tree.children(n){
        if issue(cull_child(ctx,n,child))[0]==0{return false}
    }
    true
}
impl Drop for Paragraph{
    fn drop(&mut self){
        self.preparing=None;self.prepared=None;
        if issue(packet(&[23,0,0,0,self.styles.len() as u32]))[3]!=0{
            if let Ok(list)=alloc::rc::Rc::try_unwrap(core::mem::take(&mut self.styles)){
                self.arena.retire_values(list);
            }
        }
        self.arena.retire_values(core::mem::take(&mut self.fragments.values));
    }
}
