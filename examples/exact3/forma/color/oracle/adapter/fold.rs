struct ColorReader<'a>(&'a [u8]);
impl ColorReader<'_>{
    fn get<const N:usize>(&mut self)->[u8;N]{
        let (x,tail)=self.0.split_at(N);
        self.0=tail;
        x.try_into().unwrap()
    }
    fn word(&mut self)->u32{u32::from_le_bytes(self.get())}
    fn real(&mut self)->f64{f64::from_le_bytes(self.get())}
    fn text(&mut self)->String{
        let size=self.word() as usize;
        let (s,next)=self.0.split_at(size);self.0=next;String::from_utf8(s.to_vec()).unwrap()
    }
    fn wide(&mut self)->Wide{
        use Space::*;
        let space=[Srgb,SrgbLinear,DisplayP3,DisplayP3Linear,A98Rgb,ProphotoRgb,Rec2020,
            XyzD50,XyzD65,Lab,Lch,Oklab,Oklch,Rec2100Pq,Rec2100Hlg,Rec2100Linear,Hsl,Hwb][self.word() as usize];
        let mask=self.word();
        Wide{space,c:[self.real(),self.real(),self.real()],alpha:self.real(),missing:std::array::from_fn(|i|mask&(1<<i)!=0)}
    }
    fn half(&mut self)->Half{
        let kind=self.word();
        let [_,r,g,b]=self.word().to_be_bytes();
        let a=self.real();
        let w=self.wide();
        match kind{1=>Half::Legacy(Rgba8{r,g,b,a},w),2=>Half::Wide(w),_=>unreachable!()}
    }
    fn folded(&mut self)->Folded{
        match self.word(){
            1=>Folded::One(self.half()),
            2=>Folded::Pair(self.half(),self.half()),
            3=>Folded::Host(Host::Role(self.text())),
            4=>Folded::Host(Host::Platform(self.text(),[self.text(),self.text()])),
            _=>unreachable!(),
        }
    }
}
fn view(op:u32,s:&[u8])->Vec<u8>{
    let mut dst=vec![0;128];
    loop{
        let n=laser_forma::forma_color_view(op,s,&mut dst).unwrap();
        if n!=u32::MAX{dst.truncate(n as usize);return dst}
        dst.resize(dst.len()*2,0);
    }
}
impl Half{
    pub(crate) fn legacy(c:Rgba8)->Self{
        let mut s=vec![];cpixel(&mut s,c);
        ColorReader(&view(10,&s)).half()
    }
    fn packet(self)->Vec<u8>{let mut s=vec![];chalf(&mut s,self);s}
    /// Unquantised channels in the original space.
    pub fn wide(self)->Wide{ColorReader(&view(11,&self.packet())).wide()}
    /// The CSS spelling of this half.
    pub fn css(self)->String{String::from_utf8(view(12,&self.packet())).unwrap()}
    /// The sRGB fallback in hex notation.
    pub fn clip(self)->String{String::from_utf8(view(13,&self.packet())).unwrap()}
}
impl Folded{
    pub(crate) fn side(&self,dark:bool)->Result<Half,&Host>{
        let data=view(14+dark as u32,&cfold(self));
        let mut r=ColorReader(&data);
        if r.word()==0{return Ok(r.half())}
        let Self::Host(h)=self else{unreachable!()};Err(h)
    }
    /// CSS for the full value, preserving a light and dark pair.
    pub fn css(&self)->String{String::from_utf8(view(16,&cfold(self))).unwrap()}
}
pub(crate) fn color_item(item:&Item,names:&mut dyn Names)->Result<Folded,FoldError>{
    color(std::slice::from_ref(item),names)
}
pub(crate) fn color(items:&[Item],names:&mut dyn Names)->Result<Folded,FoldError>{
    let mut s=vec![];qitems(&mut s,items);
    let mut frames=[0u32;128];
    let mut pool=vec![0;256];
    let mut work=vec![0;432];
    let mut tmp=vec![0;256];
    let mut dst=vec![0;256];
    let mut replies=vec![];
    let mut levels=vec![];
    loop{
        let n=laser_forma::forma_color(&s,&replies,&mut frames,&mut pool,&mut work,&mut tmp,&mut dst).unwrap();
        if n==u32::MAX{
            pool.resize(pool.len()*2,0);work.resize(work.len()*2,0);
            tmp.resize(tmp.len()*2,0);dst.resize(dst.len()*2,0);
            continue
        }
        let mut r=ColorReader(&dst[..n as usize]);
        let (tag,payload)=match r.word(){
            0=>{assert!(levels.is_empty());return Ok(r.folded())}
            10=>cname(&names.named(std::str::from_utf8(r.0).unwrap())?),
            11=>match crate::bound::deeper(){
                Some(level)=>{levels.push(level);(1,vec![])},
                None=>(0,vec![]),
            },
            13=>{drop(levels.pop().unwrap());(0,vec![])},
            tag=>{
                assert!(levels.is_empty());
                let id=["","forma-kind","forma-syntax","forma-unknown-token","forma-var","forma-residual","forma-reference-depth"][tag as usize];
                return fail(id,String::from_utf8(r.0.to_vec()).unwrap())
            }
        };
        cword(&mut replies,tag);cword(&mut replies,payload.len() as u32);replies.extend(payload);
    }
}
