trait Slot {
    fn slot(&self) -> (u64, String);
}
macro_rules! numeric {
    ($($t:ty),*) => {$(
        impl Slot for $t {
            fn slot(&self) -> (u64,String) { (*self as u64,String::new()) }
        }
    )*};
}
numeric!(u8, u16, u32, u64, usize);
macro_rules! textual {
    ($($t:ty),*) => {$(
        impl Slot for $t {
            fn slot(&self) -> (u64,String) { (0,self.to_string()) }
        }
    )*};
}
textual!(String, &'static str, Fragment);
fn fragment(code:&'static str, fields:&[(u64,String)], args:Vec<exact_game_data::refusal::Argument>)->Error {
    let mut numbers=[0;3];
    let mut strings=["";3];
    for (i,(n,s)) in fields.iter().enumerate(){
        numbers[i]=*n;
        strings[i]=s;
    }
    let [a,b,c]=numbers;
    let [x,y,z]=strings;
    let mut output=vec![0;512+x.len()+y.len()+z.len()];
    let n=grbindings::ffi::gr_refusal(&mut output,code[1..].parse().unwrap(),a,b,c,x.as_bytes(),y.as_bytes(),z.as_bytes()).unwrap();
    assert!(n as usize<=output.len());
    output.truncate(n as usize);
    Error(Fragment::new(String::from_utf8(output).unwrap(),code,args))
}
