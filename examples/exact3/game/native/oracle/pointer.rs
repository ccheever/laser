use std::cell::Cell;
use std::marker::PhantomData;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum CursorGrabMode {Locked,Confined,None}
enum Raw {MouseMotion {delta:(f64,f64)},Other}
struct Point {x:f64,y:f64}
enum MouseScrollDelta {LineDelta(f32,f32), PixelDelta(Point)}
enum Capture {Motion([f64;2]),Wheel([f64;2],f64),Lock(bool)}
enum Phase {Down,Up,Cancel}
#[derive(Clone,Copy,PartialEq)]
enum PointerButton {Left,Right}
enum Event {Pointer([f64;2], Phase),Button(PointerButton,bool)}
struct Side<W,B>{
    epoch:u32,contact:bool,state:(bool,bool,u32),flags:u8,w:W,p:PhantomData<B>
}
impl<W,B> Side<W,B>{
    fn window(&self)->&W{&self.w}
    fn suspend(&self,_:bool){}
    fn focus(&self,_:bool){}
    fn capture_event(&self,_:Capture){}
    fn forward(&mut self,e:Event){
        if let Event::Pointer(_,p)=e{self.flags|=match p{Phase::Cancel=>16,Phase::Down=>32,Phase::Up=>64}}
    }
    fn world(&mut self,epoch:u32,at:[f64;2]){self.epoch=epoch;self.cancel_contact(at);}
    // BUTTONS
}
// CAPTURE
// SCREEN
fn main(){
    for chunk in 0..32 {
        print!("grab {chunk} ");
        for index in 0..128 {
            let word=chunk*128+index;
            let screen=Screen::available();
            let mut side=Side{epoch:0,contact:false,flags:0,state:(false,false,0),w:&screen,p:PhantomData::<()>};
            let mut grab=WindowCapture::default();
            let mut at=[1.,2.];
            for i in 0..4 {
                let letter=(word>>(3*i))&7;
                side.flags=0;
                match letter {
                    0|1|7=>{
                        let wanted=if letter==7{grab.wanted}else{letter==0};
                        let epoch=side.epoch+u32::from(letter==7);
                        grab.demand(&mut side,wanted,epoch,at);
                    }
                    2|3=>{
                        screen.refuse_all.set(letter==3);
                        if grab.press(&mut side,true,at).is_err(){side.flags|=128;}
                    }
                    4|5=>side.pointer_button(PointerButton::Left,letter==4,at,grab.owned()),
                    6=>at[0]+=1.,
                    _=>unreachable!()
                }
                assert_eq!(screen.visible.get(),!grab.owned());
                let flags=side.flags|u8::from(grab.wanted)|(u8::from(grab.owned())<<1)
                    |(u8::from(side.contact)<<2)|(u8::from(side.state.2!=0)<<3);
                print!("{flags:02x}");
            }
        }
        println!();
    }
    let mut seen=std::collections::BTreeSet::new();
    for value in include_str!("wheel-travel.txt").lines().filter(|s|!s.starts_with('#'))
        .flat_map(|s|s.split('|').skip(1)).flat_map(str::split_whitespace).map(|s|s.parse::<f64>().unwrap())
        .chain([0.,1.,-1.5,24.,1e-18]) {
        if !seen.insert(value.to_bits()){continue}
        for scale in [1.,1.5,2.] {
            for pixels in [false,true]{
                let (x,y)=if pixels{(32.*scale,-value*scale)}else{(2.,value as f32 as f64)};
                let delta=if pixels{MouseScrollDelta::PixelDelta(Point{x,y})}else{MouseScrollDelta::LineDelta(x as f32,y as f32)};
                let Capture::Wheel([a,b],d)=wheel(delta,scale) else {panic!()};
                println!("wheel {pixels} {} {} {scale:?} {} {} {}",x.to_bits(),y.to_bits(),a.to_bits(),b.to_bits(),d.to_bits());
            }
        }
    }
}
