use std::collections::BTreeMap;
include!("abi/memo.rs");
#[derive(Copy,Clone,Debug,PartialEq)]
struct Code { offset: u32, len: u32 }
enum Value { Number(f64), Text(&'static str) }
impl Value {
    fn str(value: &'static str) -> Self { Self::Text(value) }
}
#[derive(Default)]
struct Builder { emitted: Option<Value>, next: u64 }
impl Builder {
    fn constant(&mut self, v: &Value) -> Code {
        self.emitted = Some(match v {
            Value::Text(s) => Value::Text(s),
            Value::Number(n) => Value::Number(*n),
        });
        Code { offset: (self.next >> 32) as u32, len: self.next as u32 }
    }
}
#[derive(Default)]
struct Ref {
    fixed: BTreeMap<(bool, &'static str), Code>,
    b: Builder,
}
include!("stock.rs");
fn main() {
    let count: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut s=host::Session::new(1).unwrap();
    let mut reference=Ref::default();
    let mut types=BTreeMap::new();
    let mut x=0x203aaec923bccdaf_u64;
    let mut word=[0];
    let special=["", "0", "-0.0", "inf", "-Infinity", "-NaN", "NaN", "5e-324", "1e9999", "+.0",
        "0x1", "3e+", "1.e-9999", "☃", "\0", "{[()]}\r\n", "1.5", "1.50", "\u{7f}", "a", "ab",
        "1.7976931348623157E308","2.2250738585072014E-308"];
    let mut hits=0;
    for i in 0..count {
        if i%256==0 {
            if i>0 {s.destroy(0).unwrap();}
            s.create(0).unwrap();
            reference=Ref::default();
            types.clear();
        }
        x=x.wrapping_mul(6364136223846793005).wrapping_add(1);
        let style=i%2==0;
        let key: &'static str=match i%256 {
            0..=45 => special[i%256/2],
            _ if i==255 => "9".repeat(65537).leak(),
            _ if x%4==0 => special[x as usize%special.len()],
            _ if x%4==1 => format!("{}.{}e{}",x>>32,x as u16,((x>>16)%800) as i32-400).leak(),
            _ if x%4==2 => format!("⟨[{}]\0⟩",x>>32).leak(),
            _ => format!("{}",f64::from_bits(x)).leak(),
        };
        reference.b.emitted=None;
        reference.b.next=x;
        let code=reference.fixed(style,key);
        let packed=((code.offset as u64)<<32)|code.len as u64;
        let got=s.access(0,style as u32,key.as_bytes(),false,0,&mut word).unwrap();
        match reference.b.emitted {
            Some(Value::Text(t)) => {assert_eq!(t,key);assert_eq!(got,0,"case {i} {key:?}");}
            Some(Value::Number(n)) => assert_eq!((got,word[0]),(3,n.to_bits()),"case {i} {key:?}"),
            None => {hits+=1;assert_eq!((got,word[0]),(1,packed),"case {i} {key:?}");}
        }
        if got!=1 {assert_eq!(s.access(0,style as u32,key.as_bytes(),true,packed,&mut word),Ok(4));}
        let read=s.access(0,2,key.as_bytes(),false,0,&mut word).unwrap();
        assert_eq!(match read {0=>None,1=>Some(word[0]),_=>panic!()},types.insert(key,x));
        assert_eq!(s.access(0,2,key.as_bytes(),true,x,&mut word),Ok(4));
        let bad=x.to_ne_bytes();
        if std::str::from_utf8(&bad).is_err() {
            assert_eq!(s.access(0,0,&bad,true,x,&mut word),Ok(5));
        }
    }
    assert!(hits>0);
    assert_eq!(s.access(0,0,b"",true,0,&mut []),Ok(5));
    println!("fixed {count}, hits {hits}, type replacements {count}");
}
