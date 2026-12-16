enum Event {Key(String,bool),Focus(bool),Suspend(bool)}
enum Seed {FocusKeepsButtons}
#[derive(Default)]
struct Side{state:(bool,bool,u32),contact:bool,keys:Vec<String>,keep:bool}
impl Side{
    fn forward(&mut self,_:Event){}
    fn seeded(&self,_:Seed)->bool{self.keep}
    // METHODS
}
fn main(){
    let mut s=Side::default();
    let mut state=native::GnKeys::default();
    let mut keys=[0;512];
    let names=["","a","b","MetaLeft","MetaRight","KeyW","KeyY","KeyZ","\0","🙂","é","e\u{301}"];
    let mut r=8237u32;
    for i in 0..1_000_000{
        r=r.wrapping_mul(1664525).wrapping_add(1013904223);
        let on=r&0x100!=0;
        let keep=r&0x200!=0;
        s.keep=keep;
        match r>>28{
            0=>{s.focus(on);native::gn_key_reset(&mut state,false,on,keep).unwrap();}
            1=>{s.suspend(on);native::gn_key_reset(&mut state,true,on,false).unwrap();}
            _=>{
                let code=names[(r>>11)as usize%names.len()];
                s.key(code.into(),on);
                assert!(native::gn_key(&mut state,&mut keys,code.as_bytes(),on).unwrap());
            }
        }
        for code in &s.keys {
            let a=native::gn_key_next(&mut state,&keys).unwrap();
            assert_ne!(a,0,"step {i} seed {r}");
            assert_eq!(&keys[a as usize..state.cursor as usize],code.as_bytes(),"step {i} seed {r}");
        }
        assert_eq!(native::gn_key_next(&mut state,&keys).unwrap(),0,"step {i} seed {r}");
    }
    println!("1000000 key, focus and suspension operations");
}
