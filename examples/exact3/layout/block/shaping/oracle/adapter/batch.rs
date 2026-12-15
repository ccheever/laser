fn raw(row:&[u32])->Vec<u8>{row.iter().flat_map(|w|w.to_le_bytes()).collect()}
fn dispatch_shape(row:&[u32])->[u32;16]{
    let mut v=[0;16];
    assert!(lb_native::lb_batch_dispatch(&raw(row),&mut v).unwrap());
    v
}
#[derive(Default)]
struct Directory(Vec<u32>);
impl Directory{
    fn seek(&mut self,key:&[u32],after:u32,create:bool)->(u32,bool){
        let mut r=[0;3];
        loop{
            assert!(lb_native::lb_batch_index(key,after,create,&mut self.0,&mut r).unwrap());
            if r[2]==0{return(r[0],r[1]!=0)}
            self.0.resize(r[2] as usize,0);
        }
    }
}
struct Fonts<T>{index:Directory,values:Vec<T>}
impl<T> Default for Fonts<T>{fn default()->Self{Self{index:Default::default(),values:Vec::new()}}}
impl<T:Copy> Fonts<T>{
    fn get(&mut self,k:FontId)->Option<T>{
        let (i,_)=self.index.seek(&[k.0,k.size().to_bits()],0,false);
        i.checked_sub(1).map(|j|self.values[j as usize])
    }
    fn put(&mut self,k:FontId,v:T,replace:bool){
        let (i,fresh)=self.index.seek(&[k.0,k.size().to_bits()],0,true);
        if fresh{self.values.push(v);}else if replace{self.values[i as usize-1]=v;}
    }
    fn insert(&mut self,k:FontId,v:T){self.put(k,v,true)}
}
#[derive(Default)]
struct Ready{index:Directory,values:Vec<(ShapeInput,Option<ShapeResult>)>}
fn input_key(k:&ShapeInput)->[u32;14]{
    let [a,b]=pair(k.metric_revision);let [c,d]=pair(k.paragraph.hash());
    [k.target.start as u32,k.target.end as u32,k.context.start as u32,k.context.end as u32,k.font.0,k.font.size().to_bits(),
      k.features.0,k.level.0 as u32,k.script.0,k.lang.0,a,b,c,d]
}
impl Ready{
    fn find(&mut self,k:&ShapeInput,create:bool)->Option<(usize,bool)>{
        let wire=input_key(k);
        let mut after=0;
        loop{
            let (id,fresh)=self.index.seek(&wire,after,create);
            let i=id.checked_sub(1)? as usize;
            if fresh{self.values.push((k.clone(),None));return Some((i,true));}
            let old=&self.values[i].0.paragraph;
            if old.ptr_eq(&k.paragraph)||lb_native::lb_batch_same(old.as_bytes(),k.paragraph.as_bytes()).unwrap(){return Some((i,false));}
            after=id;
        }
    }
    fn insert(&mut self,k:ShapeInput,v:Option<ShapeResult>){
        let (i,_)=self.find(&k,true).unwrap();self.values[i].1=v;
    }
}
pub(crate) struct PreparationReply{
    node:NodeKey,releases:FragmentArena,outgoing:RefCell<Vec<(NodeKey,ShapeInput)>>,
    posted:Cell<bool>,answers:RefCell<VecDeque<ShapeResult>>,
}
impl PreparationReply{
    pub fn new(node:NodeKey,releases:FragmentArena)->Self{Self{node,releases,outgoing:Default::default(),posted:Default::default(),answers:Default::default()}}
    pub fn take_post(&self)->Option<FrameStep>{
        let v=dispatch_shape(&[5,self.posted.get() as u32]);
        self.posted.set(v[1]!=0);
        (v[0]!=0).then(||FrameStep::Shape(self.outgoing.take()))
    }
    pub fn receive(&self,results:&[ShapeResult])->bool{
        let mut a=self.answers.borrow_mut();let n=a.len();
        let v=dispatch_shape(&[3,n as u32,results.len() as u32]);
        if n==0{a.reserve(results.len());}
        if (v[0] as usize)>n{a.extend(results[n..v[0] as usize].iter().cloned());}
        v[1]!=0
    }
}
impl Drop for PreparationReply{
    fn drop(&mut self){
        let v=dispatch_shape(&[15,1,0]);
        if v[0]!=0{self.releases.retire_values(self.outgoing.take());}
        if v[1]!=0{self.releases.retire_values(self.answers.take());}
    }
}
#[derive(Default)]
pub(crate) struct BatchShaper{
    text:Option<ShapeParagraph>,compared:usize,copying:Option<Transfer>,failed:Option<Transfer>,
    pub pending:VecDeque<usize>,pub preparation:Option<Rc<PreparationReply>>,ready:Ready,
    pub services:Option<Box<dyn Shaper>>,pub releases:Option<FragmentArena>,
    em:Fonts<f32>,metrics:Fonts<FontMetrics>,revision:u64,
}
impl Drop for BatchShaper{
    fn drop(&mut self){
        let v=dispatch_shape(&[15,0,self.releases.is_some() as u32]);
        if let Some(a)=&self.releases{
            if v[0]!=0{let Ready{index,values}=core::mem::take(&mut self.ready);a.retire_values(values.into_iter().zip(index.0));}
            if v[1]!=0{a.retire_values(core::mem::take(&mut self.pending));}
        }
    }
}
impl BatchShaper{
    pub fn configure(&mut self,styles:&[TextStyle],at:usize,env:EnvRevision,epoch:Epoch)->usize{
        let v=dispatch_shape(&config(styles,at,env,epoch,self.revision));
        self.revision=u64::from(v[1])|(u64::from(v[2])<<32);
        for s in &styles[at..v[0] as usize]{self.em.insert(s.font.font,s.font.size);}
        v[0] as usize
    }
    fn size(&mut self,font:FontId)->f32{
        let size=self.em.get(font);
        f32::from_bits(dispatch_shape(&[16,size.is_some() as u32,size.map_or(0,f32::to_bits)])[0])
    }
    fn answer(&mut self,r:ShapeResult){
        let i=self.pending.pop_front().unwrap();
        if let Ok(run)=&r{
            let em=self.size(self.ready.values[i].0.font);
            self.em.put(run.font,em,false);
        }
        self.ready.values[i].1=Some(r);
    }
    pub fn deliver(&mut self,runs:&[ShapeResult]){
        let v=dispatch_shape(&[12,self.pending.len() as u32,runs.len() as u32]);
        for r in &runs[..v[0] as usize]{self.answer(r.clone());}
    }
    pub fn batch(&self,node:NodeKey)->FrameStep{
        let n=self.pending.len() as u32;
        let v=dispatch_shape(&[12,n,n]);
        FrameStep::Shape(self.pending.iter().take(v[0] as usize).map(|&i|(node,self.ready.values[i].0.clone())).collect())
    }
    fn input(&self,r:&ShapeRequest<'_>)->ShapeInput{
        let v=dispatch_shape(&[17,r.shared.is_some_and(|p|p.as_ptr()==r.paragraph.as_ptr()) as u32,
            r.shared.is_some_and(|p|p.len()==r.paragraph.len()) as u32]);
        let paragraph=if v[0]!=0{r.shared.unwrap().clone()}else{r.paragraph.into()};
        ShapeInput{paragraph,
          target:r.target.clone(),context:r.context.clone(),font:r.font,features:r.features,level:r.level,script:r.script,lang:r.lang,metric_revision:self.revision}
    }
    fn queue(&mut self,input:&ShapeInput){
        let (i,fresh)=self.ready.find(input,true).unwrap();
        let v=dispatch_shape(&[10,(!fresh) as u32,self.preparation.is_some() as u32]);
        if v[0]!=0{self.pending.push_back(i);}
        if v[1]!=0{let io=self.preparation.as_ref().unwrap();io.outgoing.borrow_mut().push((io.node,input.clone()));}
    }
}
impl CollectShapes for BatchShaper{
    fn reserve(&mut self,runs:usize){
        let v=dispatch_shape(&[12,runs as u32,runs as u32]);
        self.pending.reserve(v[0] as usize);
        self.preparation.as_ref().unwrap().outgoing.borrow_mut().reserve(v[0] as usize);
    }
    fn collect(&mut self,r:&ShapeRequest<'_>){self.queue(&self.input(r));}
    fn poll_batch(&mut self)->Poll<()>{
        let io=self.preparation.as_ref().unwrap().clone();
        let mut answers=io.answers.borrow_mut();
        let v=dispatch_shape(&[4,io.outgoing.borrow().len() as u32,self.pending.len() as u32,answers.len() as u32,io.posted.get() as u32]);
        io.posted.set(v[0]!=0);
        for _ in 0..v[1]{self.answer(answers.pop_front().unwrap());}
        if v[2]!=0{Poll::Ready(())}else{Poll::Pending}
    }
}
#[derive(Default)]
struct Transfer{
    slot:usize,at:usize,count:usize,building:bool,em:f32,
    glyphs:Vec<Glyph>,flags:[Option<BitSet>;2],
}
impl Transfer{
    fn publish(&mut self,font:FontId)->ShapedRun{
        let [unsafe_to_break,unsafe_to_concat]=core::mem::take(&mut self.flags);
        ShapedRun{font,glyphs:core::mem::take(&mut self.glyphs).into_boxed_slice(),unsafe_to_break,unsafe_to_concat}
    }
    fn copy(&mut self,run:&ShapedRun)->Poll<ShapedRun>{
        let old=[self.glyphs.len(),self.flags[0].as_ref().map_or(0,Vec::len),self.flags[1].as_ref().map_or(0,Vec::len)];
        let r=dispatch_shape(&copies(run,old));
        self.glyphs.extend_from_slice(&run.glyphs[old[0]..r[0] as usize]);
        for (i,source) in [&run.unsafe_to_break,&run.unsafe_to_concat].into_iter().enumerate(){
            if let Some(data)=source{self.flags[i].as_mut().unwrap().extend_from_slice(&data[old[i+1]..r[i+1] as usize]);}
        }
        if r[3]==0{Poll::Pending}else{Poll::Ready(self.publish(run.font))}
    }
    fn fallback(&mut self,input:&ShapeInput,phase:u32)->Poll<ShapedRun>{
        let r=recipe(phase,input,self.at,self.count,self.glyphs.len(),self.em);
        let cap=match phase{0=>0,1=>4096,_=>input.target.len()};
        let mut words=vec![0;cap*5];
        let mut flags=vec![0;cap*2];
        let mut v=[0;5];
        assert!(lb_native::lb_batch_glyphs(&raw(&r),input.paragraph.as_bytes(),0,&mut words,&mut flags,&mut v).unwrap());
        self.at=v[0] as usize;
        self.count=v[1] as usize;
        self.building=v[2]!=0;
        if phase==0 && self.building{
            self.glyphs=Vec::with_capacity(self.count);
            self.flags=core::array::from_fn(|_|Some(Vec::with_capacity(self.count)));
        }
        let n=v[4] as usize;
        for g in words[..5*n].chunks_exact(5){
            self.glyphs.push(Glyph{id:g[0],advance:f32::from_bits(g[1]),x_offset:f32::from_bits(g[2]),y_offset:f32::from_bits(g[3]),cluster:g[4]});
        }
        if phase!=0{
            for i in 0..2{self.flags[i].get_or_insert_with(Vec::new).extend(flags[i*n..i*n+n].iter().map(|&x|x!=0));}
        }
        if v[3]==0{Poll::Pending}else{Poll::Ready(self.publish(input.font))}
    }
}
impl BatchShaper{
    fn perform(&mut self,r:&ShapeRequest<'_>,poll:bool)->Poll<ShapedRun>{
        let input=self.input(r);
        let id=self.ready.find(&input,false).map(|(i,_)|i);
        let value=id.map(|i|&self.ready.values[i].1);
        let same=self.copying.as_ref().is_some_and(|t|Some(t.slot)==id);
        let route=dispatch_shape(&decision(input.target.len(),value,self.failed.is_some(),same,poll))[0];
        if poll && route<4{self.copying=None;}
        match route{
            0=>{
                self.queue(&input);
                let next=dispatch_shape(&[18,poll as u32,self.preparation.is_some() as u32]);
                if next[0]==0{
                    if next[1]!=0{self.preparation.as_ref().unwrap().posted.set(true);}
                    Poll::Pending
                }else{Poll::Ready(ShapedRun{font:r.font,glyphs:Box::default(),unsafe_to_break:None,unsafe_to_concat:None})}
            }
            1=>Poll::Ready((**value.unwrap().as_ref().unwrap().as_ref().unwrap()).clone()),
            2=>Transfer{at:input.target.start,em:self.size(input.font),..Default::default()}.fallback(&input,2),
            3=>{
                let from=value.unwrap().as_ref().unwrap().as_ref().unwrap();
                let flags=[&from.unsafe_to_break,&from.unsafe_to_concat].map(|f|f.as_ref().map(|s|Vec::with_capacity(s.len())));
                self.copying=Some(Transfer{slot:id.unwrap(),glyphs:Vec::with_capacity(from.glyphs.len()),flags,..Default::default()});
                Poll::Pending
            }
            4=>{
                let from=value.unwrap().as_ref().unwrap().as_ref().unwrap();
                let answer=self.copying.as_mut().unwrap().copy(from);
                if answer.is_ready(){self.copying=None;}
                answer
            }
            5=>{
                self.failed=Some(Transfer{slot:id.unwrap(),at:input.target.start,em:self.size(input.font),..Default::default()});
                Poll::Pending
            }
            6=>{
                let f=self.failed.as_mut().unwrap();
                debug_assert_eq!(Some(f.slot),id,"poll_shape before the failed run is finished");
                let answer=f.fallback(&self.ready.values[f.slot].0,f.building as u32);
                if answer.is_ready(){self.failed=None;}
                answer
            }
            _=>unreachable!()
        }
    }
    fn service(&self,n:usize)->[u32;16]{
        dispatch_shape(&[13,self.services.is_some() as u32,u32::try_from(n).unwrap_or(u32::MAX)])
    }
}
impl Shaper for BatchShaper{
    fn collector(&mut self)->Option<&mut dyn CollectShapes>{Some(self)}
    fn poll_text(&mut self,shown:&ShapeParagraph)->Poll<Option<ShapeParagraph>>{
        let old=self.text.get_or_insert_with(||shown.clone());
        let mut v=[0;2];
        assert!(lb_native::lb_batch_text(&raw(&text_header(shown,old,self.compared)),shown.as_bytes(),old.as_bytes(),0,&mut v).unwrap());
        self.compared=v[0] as usize;
        match v[1]{0=>Poll::Pending,1=>{self.text=Some(shown.clone());Poll::Ready(None)},2=>Poll::Ready(Some(old.clone())),_=>unreachable!()}
    }
    fn poll_shape(&mut self,r:&ShapeRequest<'_>)->Poll<ShapedRun>{
        match dispatch_shape(&[14,self.pending.len() as u32,self.preparation.is_some() as u32])[0]{
            1=>return Poll::Pending,
            2=>if self.poll_batch().is_pending(){return Poll::Pending},
            _=>()
        }
        self.perform(r,true)
    }
    fn shape(&mut self,r:&ShapeRequest<'_>)->ShapedRun{
        match self.perform(r,false){Poll::Ready(run)=>run,_=>unreachable!()}
    }
    fn metrics(&mut self,font:FontId)->FontMetrics{
        if let Some(m)=self.metrics.get(font){return m;}
        let m=if self.service(0)[0]!=0{self.services.as_mut().unwrap().metrics(font)}else{
            let v=dispatch_shape(&[11,font.0,font.size().to_bits(),self.size(font).to_bits()]).map(f32::from_bits);
            FontMetrics{ascent:v[0],descent:v[1],line_gap:v[2],x_height:v[3],alphabetic_baseline:v[4],ideographic_baseline:v[5],hanging_baseline:v[6]}
        };
        self.metrics.insert(font,m);
        m
    }
    fn fallback(&mut self,text:&str,style:&FontStyle,lang:Lang)->Vec<(Range<usize>,FontId)>{
        let v=self.service(text.len());
        if v[0]!=0{self.services.as_mut().unwrap().fallback(text,style,lang)}else{vec![(0..v[1] as usize,style.font)]}
    }
    fn fallback_is_edit_local(&self)->bool{
        let v=self.service(0);
        if v[0]!=0{self.services.as_ref().unwrap().fallback_is_edit_local()}else{v[2]!=0}
    }
    fn fallback_window_limit(&self)->usize{
        let v=self.service(self.services.as_ref().map_or(usize::MAX,|h|h.fallback_window_limit()));
        if v[0]==0{usize::MAX}else{v[1] as usize}
    }
    fn fallback_window(&mut self,text:&str,target:Range<usize>,style:&FontStyle,lang:Lang)->Vec<(Range<usize>,FontId)>{
        debug_assert!(target.len()<=self.fallback_window_limit());
        let v=self.service(target.len());
        if v[0]!=0{self.services.as_mut().unwrap().fallback_window(text,target,style,lang)}else{vec![(0..v[1] as usize,style.font)]}
    }
    fn word_boundaries(&mut self,text:&str,lang:Lang)->Option<Segmentation>{
        if self.service(0)[0]!=0{self.services.as_mut().unwrap().word_boundaries(text,lang)}else{None}
    }
    fn capabilities(&self)->ShaperCapabilities{
        let v=self.service(0);
        if v[0]!=0{self.services.as_ref().unwrap().capabilities()}else{ShaperCapabilities{range_in_context:v[2]!=0,unsafe_to_break:v[3]!=0,unsafe_to_concat:v[4]!=0}}
    }
}
