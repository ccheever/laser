struct Fields<'a>(&'a [u8]);
impl Fields<'_> {
    fn u(&mut self)->u32{
        let (first,tail)=self.0.split_at(4);self.0=tail;
        u32::from_le_bytes(first.try_into().unwrap())
    }
    fn text(&mut self)->Option<String>{
        let n=self.u();
        if n==u32::MAX{return None}
        let (v,tail)=self.0.split_at(n as usize);self.0=tail;
        Some(std::str::from_utf8(v).unwrap().to_owned())
    }
    fn size(&mut self,base:Option<Length>)->Length{
        let tag=self.u();
        if tag==5{return Length::Named(self.text().unwrap())}
        if tag==6{
            let v=base.unwrap();
            assert_eq!(self.text().unwrap(),v.css());
            return v
        }
        let (v,tail)=self.0.split_at(8);self.0=tail;
        let n=f64::from_le_bytes(v.try_into().unwrap());
        match tag{2=>Length::Px(n),3=>Length::Rem(n),4=>Length::Em(n),_=>unreachable!()}
    }
}
fn invoke(op:u32,s:&[u8],answers:&[u8])->Vec<u8>{
    let mut dst=vec![0;256];
    let mut tmp=vec![0;256];
    loop{
        let n=laser_forma::forma_typeface(op,s,answers,&mut tmp,&mut dst).unwrap();
        if n!=u32::MAX {dst.truncate(n as usize);return dst}
        dst.resize(dst.len()*2,0);tmp.resize(tmp.len()*2,0);
    }
}
impl Type {
    /// Canonical CSS from K.
    pub fn css(&self)->String{String::from_utf8(invoke(33,&face_type(self),&[])).unwrap()}
    /// Property keys in K order.
    pub fn longhands(&self)->Vec<&'static str>{
        let bytes=invoke(34,&face_type(self),&[]);
        let mut input=Fields(&bytes);
        let mut keys=vec![];
        while !input.0.is_empty(){
            let key=input.text().unwrap();
            keys.push(["font-style","font-weight","font-size","line-height","font-family"].into_iter().find(|s|*s==key).unwrap())
        }
        keys
    }
}
fn resolve(op:u32,s:&str,mut names:Option<&mut dyn Names>,vocab:Option<&dyn Fn(&str)->bool>)->Result<(u32,Vec<u8>,Option<Length>),FoldError>{
    let mut answers=vec![];
    let mut alias_base=None;
    loop {
        let bytes=invoke(op,s.as_bytes(),&answers);
        let mut f=Fields(&bytes);
        let tag=f.u();
        match tag{
            1|2=>return fail(if tag==1{"forma-kind"}else{"forma-unknown-token"},std::str::from_utf8(f.0).unwrap()),
            3=>{
                let value=names.as_deref_mut().unwrap().named(std::str::from_utf8(f.0).unwrap())?;
                face_reply(&mut answers,face_answer(&value));
                if let Named::Type(Type{size:l@Length::Base(_),..})=value{alias_base=Some(l)}
            }
            4=>face_reply(&mut answers,(vocab.unwrap()(std::str::from_utf8(f.0).unwrap()) as u32,vec![])),
            _=>return Ok((tag,f.0.to_vec(),alias_base))
        }
    }
}
pub(crate) fn inferred(s:&str,vocab:&dyn Fn(&str)->bool)->Option<crate::Kind>{
    match resolve(32,s,None,Some(vocab)).unwrap().0{7=>Some(crate::Kind::Type),8=>Some(crate::Kind::Family),9=>None,_=>unreachable!()}
}
pub(crate) fn family(s:&str,names:&mut dyn Names)->Result<String,FoldError>{
    Ok(String::from_utf8(resolve(31,s,Some(names),None)?.1).unwrap())
}
pub(crate) fn fold(s:&str,names:&mut dyn Names,vocab:&dyn Fn(&str)->bool)->Result<Type,FoldError>{
    let (_,bytes,base)=resolve(30,s,Some(names),Some(vocab))?;
    let mut f=Fields(&bytes);
    let style=f.text();let weight=f.u();let size=f.size(base);let leading=f.text();
    let family=(f.u()==1).then(||std::str::from_utf8(f.0).unwrap().to_owned());
    Ok(Type{style,weight:u16::try_from(weight).ok(),size,leading,family})
}
