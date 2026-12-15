mod exact_game_core{
    pub struct Tick(pub u64);
    pub struct Player(pub u8);
    pub struct Inbound{pub topic:String,pub payload:Vec<u8>}
    pub enum InputKind{Message(Inbound)}
    pub struct InputEvent{pub at:Tick,pub player:Player,pub kind:InputKind}
}
struct On{
    covered:bool,minimised:bool,suspended:bool,closed:bool,
    period:u32,size:Option<([u32;2],f64)>
}
impl On{
    // VISIBLE
}
struct Session(u32);
impl Session{
    fn next_tick(&self)->Option<exact_game_core::Tick>{None}
    fn input(&mut self,_:exact_game_core::InputEvent)->Result<(),String>{self.0|=64;Ok(())}
    fn wake(&mut self){}
    fn stop(&mut self){self.0|=256}
    fn suspend(&mut self,_:bool){}
    fn set_visible(&mut self,_:bool)->Result<(),String>{self.0|=4096;Ok(())}
}
enum Seed{PointerBeforeSize,InputDropped}
enum Event{Size([u32;2],f64),Visible(bool),Period(u32),Redraw,Message(String,Vec<u8>),Serve,Close,Suspend(bool),Pointer(usize),Focus(bool),Key}
struct World{on:On,session:Session,display:Session,consumer:Option<((),Session)>,mask:u32}
impl World{
    fn is(&self,s:Seed)->bool{self.mask&(1<<(4+s as u32))!=0}
    fn serve(&mut self)->Result<(),String>{self.session.0|=128;Ok(())}
    fn follow(&mut self)->Result<(),String>{self.session.0|=1024;Ok(())}
    fn admit(&mut self,e:Event)->Result<(),String>{if matches!(e,Event::Focus(false)){self.session.0|=512}else{self.session.0|=2048}Ok(())}
    // APPLY
}
// STOP
fn main(){
    for mask in 0..16{
        for kind in 1..=10{
            for arg in [false,true]{
                if !arg && ![1,2,8,9,10].contains(&kind){continue}
                let mask=if !arg && kind>=9 {mask|if kind==9 {16}else{32}}else{mask};
                let on=On{covered:mask&2!=0,minimised:mask&1!=0,closed:mask&8!=0,suspended:mask&4!=0,size:None,period:0};
                let mut w=World{on,session:Session(0),display:Session(0),consumer:None,mask};
                let event=match kind{
                    1=>Event::Size([arg as u32,4],1.0),2=>Event::Visible(arg),3=>Event::Period(1),4=>Event::Redraw,
                    5=>Event::Message(String::new(),vec![]),6=>Event::Serve,7=>Event::Close,8=>Event::Suspend(arg),
                    9=>Event::Pointer(0),_=>Event::Key
                };
                w.apply(event).unwrap();
                let o=w.on;
                let mut bits=w.session.0|w.display.0;
                for (i,v) in [o.minimised,o.covered,o.suspended,o.closed,o.size.is_some(),o.period!=0].into_iter().enumerate(){
                    if v{bits|=1<<i}
                }
                println!("apply {} {kind} {} {arg} {} {} {bits}",mask&15,arg as u32,mask&16!=0,mask&32!=0);
            }
        }
    }
    for h in [true,false]{for r in [true,false]{println!("ends {h} {r} {}",stop_ends(h,r))}}
}
