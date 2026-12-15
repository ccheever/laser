pub(crate) fn split(text:&str)->Vec<&str>{
    let mut rows=vec![0;64];
    loop {
        let n=laser_forma::forma_shadow_split(text.as_bytes(),&mut rows).unwrap();
        if n==u32::MAX {rows.resize(rows.len()*2,0);continue}
        return rows[..n as usize].chunks_exact(8).map(|pair|{
            let a=u32::from_le_bytes(pair[..4].try_into().unwrap()) as usize;
            let b=u32::from_le_bytes(pair[4..].try_into().unwrap()) as usize;
            &text[a..b]
        }).collect();
    }
}
struct Stream<'a>(&'a [u8]);
impl<'a> Stream<'a>{
    fn get(&mut self,n:usize)->&'a [u8]{let (a,b)=self.0.split_at(n);self.0=b;a}
    fn u(&mut self)->u32{u32::from_le_bytes(self.get(4).try_into().unwrap())}
    fn number(&mut self)->f64{f64::from_le_bytes(self.get(8).try_into().unwrap())}
    fn text(&self)->&str{std::str::from_utf8(self.0).unwrap()}
}
fn drive(op:u32,data:&[u8],answers:&[u8])->Vec<u8>{
    let mut dst=vec![0;256];let mut work=vec![0;32];
    loop{
        let n=if op<=43{laser_forma::forma_shadow_fold(op,data,answers,&mut dst)}
              else{laser_forma::forma_shadow_view(op,data,answers,&mut work,&mut dst)}.unwrap();
        if n!=u32::MAX{dst.truncate(n as usize);return dst}
        dst.resize(dst.len()*2,0);work.resize(work.len()*2,0)
    }
}
pub(crate) fn looks(value:&str,length:&mut dyn FnMut(&str)->bool,named:&dyn Fn(&str)->bool)->bool{
    let (data,_)=shadow_data(value);let mut answers=vec![];
    loop{
        let out=drive(41,&data,&answers);
        let mut s=Stream(&out);
        let v=match s.u(){0=>return false,1=>return true,3=>length(s.text()),4=>named(s.text()),_=>unreachable!()};
        qreply(&mut answers,(v as u32,vec![]))
    }
}
pub(crate) fn fold(value:&str,text:bool,names:&mut dyn Names)->Result<Shadows,FoldError>{
    let (data,items)=shadow_data(value);
    let mut answers=vec![];let mut colors=vec![];let mut alias=None;
    loop{
        let out=drive(42+text as u32,&data,&answers);
        let mut s=Stream(&out);
        let tag=s.u();
        let reply=match tag{
            0=>{
                let mut palette=colors.into_iter();
                let mut list=vec![];
                for _ in 0..s.u(){
                    let inset=s.u()!=0;let count=s.u();let color=(s.u()!=0).then(||palette.next().unwrap());
                    let mut lengths=vec![];
                    for _ in 0..count{
                        let kind=s.u();let n=s.u() as usize;
                        lengths.push(match kind{
                            2=>ShadowLength::Px(s.number()),
                            6=>{let Length::Base(r)=crate::residual::forma_unpack(s.get(n))else{unreachable!()};ShadowLength::Base(r)}
                            _=>unreachable!()
                        })
                    }
                    list.push(Shadow{lengths,inset,color})
                }
                return Ok(Shadows{text,list})
            }
            3=>{let v=names.named(s.text())?;let a=shadow_answer(&v);if let Named::Shadow(row)=v{alias=Some(row)}a}
            5=>(names.base(s.text()) as u32,vec![]),
            14=>qlength(&crate::measure::length(std::slice::from_ref(&items[s.u() as usize]),names,&|_|false)?),
            15=>{colors.push(fold::color_item(&items[s.u() as usize],names)?);(0,vec![])},
            16=>return Ok(alias.unwrap()),
            _=>return fail(match tag{1=>"forma-kind",6=>"forma-syntax",7=>"forma-value-size",10=>"forma-value-depth",_=>unreachable!()},s.text())
        };
        qreply(&mut answers,reply)
    }
}
fn fold_pixels(op:u32,view:ShadowView,base:&dyn Fn(&str)->Option<f64>)->Option<Vec<u8>>{
    let mut answers=vec![];
    loop{
        let out=drive(op,&view.bytes,&answers);
        let mut s=Stream(&out);
        match s.u(){
            0=>return Some(s.0.to_vec()),1=>return None,
            17=>{
                let ShadowLength::Base(r)=view.lengths[s.u() as usize] else{unreachable!()};
                let v=r.fold(base);
                qreply(&mut answers,(v.is_some() as u32,v.map_or(vec![],|n|n.to_le_bytes().to_vec())))
            }
            _=>unreachable!()
        }
    }
}
impl ShadowLength {
    /// Canonical shadow dimension.
    pub fn css(&self)->String{String::from_utf8(drive(48,&shadow_view(48,&[],Some(self)).bytes,&[])).unwrap()}
    /// Resolve this length in one host column.
    pub fn px(&self,base:&dyn Fn(&str)->Option<f64>)->Option<f64>{
        Some(Stream(&fold_pixels(47,shadow_view(47,&[],Some(self)),base)?).number())
    }
}
impl Shadows{
    /// Canonical shadow list text.
    pub fn css(&self)->String{String::from_utf8(drive(44,&shadow_view(44,&self.list,None).bytes,&[])).unwrap()}
    /// Distinct base names in first-use order.
    pub fn bases(&self)->Vec<&str>{
        let view=shadow_view(45,&self.list,None);
        drive(45,&view.bytes,&[]).chunks_exact(4).map(|b|{
            let off=Stream(b).u();view.names.iter().find(|(p,_)|*p==off).unwrap().1
        }).collect()
    }
    /// Reconstruct the row from K's sequence of absolute lengths.
    pub fn folded(&self,base:&dyn Fn(&str)->Option<f64>)->Option<Shadows>{
        let bytes=fold_pixels(46,shadow_view(46,&self.list,None),base)?;
        let mut pixels=Stream(&bytes);
        let mut copy=self.clone();
        for item in &mut copy.list{for l in &mut item.lengths{*l=ShadowLength::Px(pixels.number())}}
        assert!(pixels.0.is_empty());
        Some(copy)
    }
}
