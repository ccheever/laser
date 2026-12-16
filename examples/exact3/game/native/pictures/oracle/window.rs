include!(env!("TINY_ABI"));
#[derive(Copy,Clone,PartialEq,Debug)]
struct Size{width:u32,height:u32}
struct Layer{extent:[u32;2],strict:bool,reject_loss:bool,on_attach:Option<fn(&mut VulkanDevice)>}
const SURFACE:u32=1;
struct VulkanDevice{reply:u32,tolerate:bool,attached:bool}
impl VulkanDevice {
    fn attach_test_window(&mut self,surface:u32,_:Size,_:Size,tolerate:bool)->Result<bool,String>{
        assert!(self.attached && surface==SURFACE);
        self.tolerate=tolerate;
        match self.reply {0=>Ok(false),1=>Ok(true),_=>Err("driver error".into())}
    }
}
include!(env!("TINY_ATTACH"));
fn main(){
    let n=std::env::var("N").unwrap().parse::<u32>().unwrap();
    let mut seed=828218u32;
    for i in 0..n {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let bits=if i<24{i}else{seed};
        let l=Layer{extent:[seed,!seed],strict:bits&1!=0,reject_loss:bits&2!=0,on_attach:Some(|d|d.attached=true)};
        let renewal=bits&4!=0;
        let reply=bits/8%3;
        let mut d=VulkanDevice{reply,tolerate:false,attached:false};
        let expected=attach(&mut d,&l,extent([10,7]),renewal);
        if i<24 {
            let code=match &expected {Ok(b)=>u32::from(*b),Err(e) if e=="driver error"=>3,_=>2};
            println!("pub fn test_attach_{i}() -> bool:");
            println!("\tlet a=gnw_attach(renewal: {renewal},strict: {},reject: {},reply: {reply})",l.strict,l.reject_loss);
            println!("\treturn a.tolerate=={} and a.outcome=={code}",d.tolerate);
        }
        let a=ffi::gnw_attach(renewal,l.strict,l.reject_loss,reply).unwrap();
        assert_eq!(d.tolerate,a.tolerate,"case {i} bits {bits}");
        let result=match a.outcome {
            0=>Ok(false),1=>Ok(true),
            2=>{
                let mut dst=[33;128];
                let size=ffi::gnw_loss(&mut dst).unwrap() as usize;
                let mut edge=[33;128];
                assert_eq!(ffi::gnw_loss(&mut edge[..size-1]).unwrap(),0);
                assert_eq!(edge,[33;128]);
                assert_eq!(ffi::gnw_loss(&mut edge[..size]).unwrap() as usize,size);
                assert_eq!(edge,dst);
                Err(String::from_utf8(dst[..size].to_vec()).unwrap())
            }
            3=>Err("driver error".into()),_=>unreachable!()
        };
        assert_eq!(expected,result,"case {i} bits {bits}");
    }
    println!("{n}");
}
