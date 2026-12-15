fn word(s:&[u8])->u32{u32::from_le_bytes(s[..4].try_into().unwrap())}
fn number(s:&[u8])->f64{f64::from_le_bytes(s[..8].try_into().unwrap())}
fn unpack(s:&[u8])->Residual{
    let mut terms=vec![];
    let mut at=16;
    while at<s.len(){
        let next=at+word(&s[at..]) as usize;
        let tag=word(&s[at+4..]);
        let value=number(&s[at+8..]);
        at+=16;
        let atom=if tag==1{
            Atom::Base(String::from_utf8(s[at..next].to_vec()).unwrap())
        }else{
            let mut args=vec![];
            while at<next{
                let end=at+word(&s[at..]) as usize;
                args.push(unpack(&s[at..end]));
                at=end;
            }
            match tag{2=>Atom::Min(args),3=>Atom::Max(args),4=>Atom::Clamp(Box::new(args.try_into().unwrap())),_=>unreachable!()}
        };
        terms.push((atom,value));at=next;
    }
    Residual{terms,px:number(&s[8..])}
}
fn send(op:u32,data:&[u8],bits:u64,answers:&[u64])->Vec<u8>{
    let mut dst=vec![0;data.len()+64];
    let mut work=vec![0;data.len()/4];
    loop{
        let n=laser_forma::forma_residual(op,data,bits,answers,&mut work,&mut dst).unwrap();
        if n==u32::MAX {dst.resize(dst.len()*2,0);continue}
        assert_ne!(n,u32::MAX-1);
        dst.truncate(n as usize);
        return dst;
    }
}
impl Residual{
    fn request(&self,op:u32,n:f64)->Vec<u8>{send(op,&Packet::pack([self]).bytes,n.to_bits(),&[])}
    pub(crate) fn base(name:&str)->Self{unpack(&send(0,name.as_bytes(),0,&[]))}
    pub(crate) fn px(n:f64)->Self{unpack(&send(1,&[],n.to_bits(),&[]))}
    pub(crate) fn constant(&self)->Option<f64>{
        let b=self.request(2,0.);(word(&b)==0).then(||number(&b[4..]))
    }
    /// Single unscaled base, as determined by K.
    pub fn bare(&self)->Option<&str>{
        let packet=Packet::pack([self]);
        (word(&send(3,&packet.bytes,0,&[]))==1).then(||packet.names[0].1)
    }
    pub(crate) fn plus(self,other:Self,sign:f64)->Self{
        unpack(&send(4,&Packet::pack([&self,&other]).bytes,sign.to_bits(),&[]))
    }
    pub(crate) fn times(self,n:f64)->Self{unpack(&self.request(5,n))}
    pub(crate) fn over(self,n:f64)->Self{unpack(&self.request(6,n))}
    pub(crate) fn pick(args:Vec<Self>,max:bool)->Self{
        unpack(&send(7+u32::from(max),&Packet::pack(&args).bytes,0,&[]))
    }
    pub(crate) fn clamp(a:Self,b:Self,c:Self)->Self{
        unpack(&send(9,&Packet::pack([&a,&b,&c]).bytes,0,&[]))
    }
    pub(crate) fn atoms(&self)->usize{word(&self.request(10,0.)) as usize}
    pub(crate) fn finite(&self)->bool{word(&self.request(11,0.))!=0}
    /// Borrow the distinct names in the order K published them.
    pub fn bases(&self)->Vec<&str>{
        let p=Packet::pack([self]);
        send(12,&p.bytes,0,&[]).chunks_exact(4).map(|v|p.name(word(v))).collect()
    }
    /// Answer the next base request until a value or refusal is published.
    pub fn fold(&self,base:&dyn Fn(&str)->Option<f64>)->Option<f64>{
        let p=Packet::pack([self]);
        let mut answers=vec![];
        let mut missing=0;
        loop{
            let reply=send(14,&p.bytes,missing,&answers);
            match word(&reply){
                0=>return Some(number(&reply[4..])),
                1=>return None,
                2=>match base(p.name(word(&reply[4..]))){
                    Some(n)=>answers.push(n.to_bits()),None=>missing=1
                },
                _=>unreachable!(),
            }
        }
    }
    /// The CSS representation produced by K.
    pub fn css(&self)->String{String::from_utf8(self.request(13,0.)).unwrap()}
}
pub(crate) fn forma_packet(r:&Residual)->Vec<u8>{Packet::pack([r]).bytes}
pub(crate) fn forma_unpack(b:&[u8])->crate::Length{crate::Length::Base(unpack(b))}
