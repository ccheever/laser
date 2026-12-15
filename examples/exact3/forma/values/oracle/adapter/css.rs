struct Tape<'a>(&'a [u8]);
impl Tape<'_> {
    fn word(&mut self) -> u32 {
        let (v,rest)=self.0.split_at(4);
        self.0=rest;
        u32::from_le_bytes(v.try_into().unwrap())
    }
    fn text(&mut self) -> String {
        let n=self.word() as usize;
        let (v,rest)=self.0.split_at(n);
        self.0=rest;
        String::from_utf8(v.to_vec()).unwrap()
    }
    fn number(&mut self) -> f64 {
        let (v,rest)=self.0.split_at(8);
        self.0=rest;
        f64::from_le_bytes(v.try_into().unwrap())
    }
    fn items(&mut self)->(Vec<Item>,u32) {
        let mut items=vec![];
        while !self.0.is_empty(){
            let tag=self.word();
            items.push(match tag {
                0=>Item::Ident(self.text()), 1=>Item::Hash(self.text()),
                2=>Item::Number(self.number()), 3=>Item::Percent(self.number()),
                4=>Item::Dim(self.number(), self.text()), 5=>Item::Str(self.text()),
                6=>{
                    let name=self.text();
                    let mut args=vec![];
                    loop {
                        let (arg,sep)=self.items();
                        if sep!=11 {args.push(arg);}
                        if sep!=9 {break}
                    }
                    Item::Func(name,args,self.text())
                }
                7=>Item::Slash, 8=>Item::Op(char::from_u32(self.word()).unwrap()),
                9..=11=>return (items,tag),
                _=>panic!("bad item {tag}"),
            })
        }
        (items,0)
    }
}
fn request(op:u32,s:&str,x:&str)->Vec<u8> {
    let mut dst=vec![0;256];
    loop {
        let n=laser_forma::forma_css(op,s.as_bytes(),x.as_bytes(),&mut dst).unwrap();
        if n!=u32::MAX {dst.truncate(n as usize);return dst;}
        dst.resize(dst.len().checked_mul(2).unwrap(),0);
    }
}
fn id(tag:u32)->&'static str {
    match tag {1=>"forma-syntax", 2=>"forma-value-size", 3=>"forma-value-depth", _=>unreachable!()}
}
fn diagnostic(bytes:Vec<u8>)->Option<(&'static str,String)>{
    let mut t=Tape(&bytes);
    let tag=t.word();
    (tag!=0).then(||(id(tag),String::from_utf8(t.0.to_vec()).unwrap()))
}
pub(crate) fn over_bytes(what:&str,text:&str)->Option<(&'static str,String)> {
    diagnostic(request(2,text,what))
}
pub(crate) fn over_limit(text:&str)->Option<(&'static str,String)> {
    diagnostic(request(1,text,""))
}
pub(crate) fn refusal_id(text:&str,why:&str)->&'static str {
    id(Tape(&request(3,text,why)).word())
}
pub(crate) fn parse(text:&str)->Result<Vec<Item>,String>{
    let bytes=request(0,text,"");
    let mut t=Tape(&bytes);
    if t.word()!=0 {return Err(String::from_utf8(t.0.to_vec()).unwrap())}
    let (items,end)=t.items();
    assert_eq!(end,0);
    Ok(items)
}
