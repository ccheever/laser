fn icons_call(op:u32,s:&[u8])->Vec<u8>{
    let mut work=vec![0;128];
    let mut tmp=vec![0;256];
    let mut dst=vec![0;512];
    loop {
        let n=laser_forma::forma_icons(op,s,&mut work,&mut tmp,&mut dst).unwrap();
        if n!=u32::MAX {dst.truncate(n as usize);return dst}
        work.resize(work.len()*2,0);
        tmp.resize(tmp.len()*2,0);
        dst.resize(dst.len()*2,0);
    }
}
struct IconReader<'a>(&'a [u8]);
impl IconReader<'_>{
    fn word(&mut self)->u32{
        let (w,next)=self.0.split_at(4);self.0=next;u32::from_le_bytes(w.try_into().unwrap())
    }
    fn text(&mut self)->String{
        let n=self.word() as usize;
        let (w,next)=self.0.split_at(n);self.0=next;String::from_utf8(w.to_vec()).unwrap()
    }
    fn parts(&mut self)->[Option<String>;3]{
        std::array::from_fn(|_|{let s=self.text();(!s.is_empty()).then_some(s)})
    }
}
#[cfg(test)]
fn sources(value:&str)->Result<[Option<String>;3],String>{
    let d=icons_call(0,value.as_bytes());
    let mut r=IconReader(&d);
    if r.word()!=0{return Err(String::from_utf8(r.0.to_vec()).unwrap())}
    Ok(r.parts())
}
pub(crate) fn misplaced(t:&Token)->bool{
    IconReader(&icons_call(1,&iconpack(std::slice::from_ref(t),&[]))).word()!=0
}
pub(crate) fn aliased(icons:&mut [Token]){
    let data=icons_call(2,&iconpack(icons,&[]));
    let mut r=IconReader(&data);
    let values:Vec<_>=icons.iter().map(|t|t.value.clone()).collect();
    for t in icons {t.value=values[r.word() as usize].clone()}
    assert!(r.0.is_empty());
}
pub(crate) fn check(icons:&[Token],tokens:&[Token])->(Vec<Icon>,Vec<Diagnostic>){
    let data=icons_call(3,&iconpack(icons,tokens));
    let mut r=IconReader(&data);
    let mut items=vec![];
    let mut errors=vec![];
    while !r.0.is_empty(){
        let n=r.word() as usize;
        let id=r.word();
        let line=r.word();
        let col=r.word();
        let (d,next)=r.0.split_at(n-16);
        r.0=next;
        if id==0{
            let mut p=IconReader(d);
            let written=p.word();
            let name=p.text();
            let [sf,material,svg]=p.parts();
            items.push(Icon{name,sf,material,svg,line,col,written});
        }else{
            let id=["","forma-duplicate","forma-icon-name","forma-kind","forma-icon-axis"][id as usize];
            errors.push(Diagnostic{id,message:String::from_utf8(d.to_vec()).unwrap(),line,col});
        }
    }
    (items,errors)
}
