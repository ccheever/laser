// Thin Rust test surface. The only linked implementation is libschema.a.
#![allow(dead_code,unused_imports)]
extern crate alloc;
mod k {include!(concat!(env!("S"),"/native/schema.rs"));}
include!(concat!(env!("S"),"/declarations.rs"));

#[derive(Default,Debug)]
pub struct IdHasher(u64);
impl std::hash::Hasher for IdHasher {
    fn finish(&self)->u64{self.0}
    fn write(&mut self,s:&[u8]){self.0=k::sc_hash_bytes(self.0,s).unwrap()}
    fn write_u32(&mut self,v:u32){self.write_u64(v as _)}
    fn write_usize(&mut self,v:usize){self.write_u64(v as _)}
    fn write_u64(&mut self,v:u64){self.0=k::sc_hash_word(self.0,v).unwrap()}
}
impl NodeType {
    pub fn scrolls_by_default(self)->bool{k::sc_node(self as _).unwrap()&64!=0}
    pub fn from_wire(x:u8)->Option<Self>{Self::decode(k::sc_wire(b"NodeType",x as _).unwrap())}
}
impl Overflow {
    pub fn computed(self,other:Self)->Self{Self::decode(k::sc_computed(self as _,other as _).unwrap()).unwrap()}
}
#[derive(Copy,Clone)]
pub struct StyleMask{pub words:[u64;4]}
impl StyleMask {
    pub const EMPTY:Self=Self{words:[0;4]};
    pub fn set(&mut self,id:StyleId){assert!(k::sc_set(&mut self.words,id as _,true).unwrap())}
    pub fn has(&self,id:StyleId)->bool{k::sc_next(&self.words,id as _).unwrap()==id as u32}
    pub fn iter(self)->impl Iterator<Item=StyleId>{
        let mut pos=0;
        std::iter::from_fn(move||{
            let id=StyleId::decode(k::sc_next(&self.words,pos).unwrap())?;
            pos=id as u32+1;
            Some(id)
        })
    }
}
pub mod confirmation {
    use super::k;
    pub fn is_alert(t:usize,a:usize,c:usize)->bool{k::sc_is_alert(t.try_into().unwrap(),a.try_into().unwrap(),c.try_into().unwrap()).unwrap()}
    pub fn alert_text(label:Option<&str>,lines:&[String])->(Option<String>,Option<String>){
        let label=label.unwrap_or_default();
        let mut text=String::new();
        let ends=lines.iter().map(|line|{text.push_str(line);text.len() as u32}).collect::<Vec<_>>();
        let mut buf=vec![0;label.len()+text.len()+lines.len()];
        let lengths=k::sc_alert_text(label.as_bytes(),text.as_bytes(),&ends,&mut buf).unwrap();
        let mut start=0;
        let mut unpack=|n:u32|{
            if n==u32::MAX {return None}
            let a=start;start+=n as usize;
            Some(String::from_utf8(buf[a..start].to_vec()).unwrap())
        };
        (unpack((lengths>>32) as u32),unpack(lengths as u32))
    }
    include!(concat!(env!("S"),"/confirmation_tests.rs"));
}
pub mod metrics {
    use super::k;
    #[derive(Copy,Clone)]
    pub enum Column {Web,Ios,Mac,Neutral,Material,Terminal}
    pub fn length_in(i:usize,c:Column,em:f32,rem:f32)->Option<f32>{
        let mut v=[0.];k::sc_length_in(i as _,c as _,em,rem,&mut v).unwrap().then_some(v[0])
    }
    pub fn text_style_size(i:u8,root:f32)->f32{k::sc_text_style_size(i as _,root).unwrap()}
    include!(concat!(env!("S"),"/metrics_tests.rs"));
}
fn message(code:u32)->&'static str{
    static ERR:std::sync::OnceLock<[String;5]>=std::sync::OnceLock::new();
    &ERR.get_or_init(||std::array::from_fn(|i|{
        let mut b=[0;256];let n=k::sc_font_error(i as u32+17,&mut b).unwrap();
        String::from_utf8(b[..n as usize].to_vec()).unwrap()
    }))[(code-17) as usize]
}
macro_rules! fonts {
    ($name:ident,$t:ty,$n:literal,$axes:literal,$view:ident,$decode:expr,$encode:expr)=>{
        #[derive(Clone,Copy,Debug,Default,PartialEq)]
        pub struct $name { data:[(u32,$t);$n], n:usize }
        impl $name {
            pub const MAX:usize=$n;
            pub fn $view(&self)->&[(u32,$t)]{&self.data[..self.n]}
            pub fn is_empty(&self)->bool{self.n==0}
            fn unpack(words:&[u32],n:usize)->Self{
                let mut v=Self::default();v.n=n;
                for (pair,row) in v.data.iter_mut().zip(words.chunks_exact(2)).take(n) {*pair=(row[0],($decode)(row[1]));}
                v
            }
            pub fn check(s:&str)->Result<Self,&'static str>{
                let mut words=[0;$n*2];
                let n=k::sc_font_parse(s.as_bytes(),$axes,&mut words).unwrap();
                if n>$n {return Err(if $axes {"invalid"}else{super::message(n)})}
                Ok(Self::unpack(&words,n as usize))
            }
            pub fn parse(s:&str)->Option<Self>{Self::check(s).ok()}
            fn words(&self)->[u32;$n*2]{
                let mut w=[0;$n*2];
                for (p,(a,b)) in w.chunks_mut(2).zip(self.$view()){p[0]=*a;p[1]=($encode)(*b);}
                w
            }
            pub fn get(&self,tag:&[u8;4])->Option<$t>{
                let v=k::sc_font_get(&self.words()[..self.n*2],u32::from_be_bytes(*tag)).unwrap();
                (v!=u64::MAX).then(||($decode)(v as u32))
            }
            pub fn css(&self)->String{
                let mut buf=[0;1024];let n=k::sc_font_css(&self.words()[..self.n*2],$axes,&mut buf).unwrap();
                String::from_utf8(buf[..n as usize].to_vec()).unwrap()
            }
        }
    }
}
pub mod font_features {
    use super::k;
    fonts!(FontFeatures,u32,16,false,features,std::convert::identity,std::convert::identity);
    impl FontFeatures {pub const MAX_VALUE:u32=65535;}
    include!(concat!(env!("S"),"/font_features_tests.rs"));
}
pub mod font_variations {
    use super::k;
    fonts!(FontVariations,f32,8,true,axes,f32::from_bits,f32::to_bits);
    include!(concat!(env!("S"),"/font_variations_tests.rs"));
}
pub use font_features::FontFeatures;
pub use font_variations::FontVariations;
mod symbols {
    use super::k;
    #[derive(Debug,Copy,Clone,PartialEq)]
    pub struct Icon<'a>{pub sf:&'a str,pub view_box:&'a str,pub path:&'a str,pub svg:&'a str,pub even_odd:bool}
    impl<'a> Icon<'a>{
        pub fn parse(s:&'a str)->Option<Self>{
            let mut p=[0;4];
            let rule=k::sc_icon(s.as_bytes(),&mut p).unwrap();
            if rule==0{return None}
            let [a,b,d,c]=p.map(|v|v as usize);
            Some(Self{sf:&s[5..a],view_box:&s[a+1..b],path:&s[d..c],svg:&s[c+1..],even_odd:rule==2})
        }
        pub fn form(&self)->String{
            let mut buf=vec![0;self.sf.len()+self.view_box.len()+self.path.len()+self.svg.len()+16];
            let n=k::sc_icon_form(self.sf.as_bytes(),self.view_box.as_bytes(),self.path.as_bytes(),self.svg.as_bytes(),self.even_odd,&mut buf).unwrap();
            buf.truncate(n as usize);String::from_utf8(buf).unwrap()
        }
    }
    #[derive(Debug,Copy,Clone,PartialEq)]
    pub struct SymbolPath<'a>{pub d:&'a str,pub filled:bool,pub even_odd:bool,pub view_box:&'a str}
    #[derive(Debug,Copy,Clone)]
    pub enum SymbolSet{Web,Fluent,Material}
    // Recover the borrowed slice from K's byte answer, without leaking buffers.
    fn field(s:&str,set:u32,op:u32)->Option<&str>{
        let mut buf=vec![0;8];
        let n=loop {
            match k::sc_symbol(s.as_bytes(),set,op,&mut buf).unwrap() {
                u32::MAX => return None,
                n if n==u32::MAX-1 => buf.resize(buf.len().checked_mul(2).unwrap(),0),
                n => break n,
            }
        };
        let answer=&buf[..n as usize];
        for storage in [s.as_bytes(),include_bytes!(concat!(env!("S"),"/table.bin")).as_slice(),b"0 0 24 24"] {
            let at=k::base_find(storage,answer,0).unwrap();
            if at>=0 {return Some(std::str::from_utf8(&storage[at as usize..at as usize+answer.len()]).unwrap())}
        }
        panic!("K result has no backing store")
    }
    pub fn apple_symbol_name(s:&str)->&str{field(s,0,0).unwrap()}
    pub fn symbol_path(s:&str)->Option<SymbolPath<'_>>{symbol_path_in(s,SymbolSet::Web)}
    pub fn symbol_path_in(s:&str,set:SymbolSet)->Option<SymbolPath<'_>>{
        let flags=k::sc_symbol(s.as_bytes(),set as _,3,&mut []).unwrap();
        if flags==0{return None}
        Some(SymbolPath{d:field(s,set as _,1)?,view_box:field(s,set as _,2)?,filled:flags&2!=0,even_odd:flags&4!=0})
    }
    pub fn symbol(s:&str)->Option<(&str,&str,bool)>{
        Some((field(s,0,8)?,field(s,0,9)?,symbol_path(s)?.filled))
    }
    include!(concat!(env!("S"),"/symbols_tests.rs"));
}
pub use symbols::*;
