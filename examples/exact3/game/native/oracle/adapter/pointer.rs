    pub fn take(window: W) -> Result<Self, W::Error> {
        let mut request=gn::gn_grab(0,true).unwrap();
        loop {
            let completion=match request {
                1=>window.grab(CursorGrabMode::Locked),
                2=>window.grab(CursorGrabMode::Confined),
                3=>{window.show(false);return Ok(Self(window))}
                _=>unreachable!()
            };
            request=gn::gn_grab(request,completion.is_ok()).unwrap();
            if request==4 {return Err(completion.unwrap_err())}
        }
    }
}
impl<W: Cursor> Drop for Grab<W> {
    fn drop(&mut self) {
        let ok=self.0.grab(CursorGrabMode::None).is_ok();
        let request=gn::gn_grab(5,ok).unwrap();
        if request==6 { self.0.show(true); }
        if gn::gn_grab(request,ok).unwrap()==7 {
            eprintln!("cursor release failed; fix: close the window");
        }
    }
}

pub(super) struct WindowCapture<W: Cursor> {
    grab: Option<Grab<W>>,
    state: u32,
}
impl<W: Cursor> Default for WindowCapture<W> {
    fn default()->Self {Self{grab:None,state:0}}
}
impl<W: Cursor> WindowCapture<W> {
    pub(super) fn owned(&self)->bool { self.state&2!=0 }
    pub(super) fn release(&mut self)->bool {
        self.state&=1;
        self.grab.take().is_some()
    }
    pub(super) fn demand<B>(&mut self,side:&mut Side<W,B>,wanted:bool,epoch:u32,at:[f64;2]){
        let next=gn::gn_demand(self.state,wanted,side.epoch,epoch).unwrap();
        self.state=next&3;
        if next&4!=0 {
            drop(self.grab.take());
            side.capture_event(Capture::Lock(false));
        }
        if next&8!=0 {side.world(epoch,at);}
    }
    pub(super) fn press<B>(&mut self,side:&mut Side<W,B>,focused:bool,at:[f64;2])->Result<bool,W::Error>
    where W: Clone {
        if !gn::gn_press(self.state,focused).unwrap(){return Ok(false)}
        self.grab=Some(Grab::take(side.window().clone())?);
        self.state|=2;
        side.suspend(false);
        side.focus(true);
        side.captured(at);
        Ok(true)
    }
}
pub(super) fn motion(event:&Raw,captured:bool)->Option<Capture>{
    let mouse=matches!(event,Raw::MouseMotion{..});
    if !gn::gn_motion(mouse,captured).unwrap(){return None}
    let Raw::MouseMotion{delta:(x,y)}=event else{unreachable!()};
    Some(Capture::Motion([*x,*y]))
}
pub(super) fn wheel(delta:MouseScrollDelta,scale:f64)->Capture{
    let (x,y,pixels)=match delta{
        MouseScrollDelta::LineDelta(x,y)=>(f64::from(x),f64::from(y),false),
        MouseScrollDelta::PixelDelta(p)=>(p.x,p.y,true),
    };
    let mut dst=[0;3];
    assert!(gn::gn_wheel(x.to_bits(),y.to_bits(),pixels,scale,&mut dst).unwrap());
    let [a,b,d]=dst.map(f64::from_bits);
    Capture::Wheel([a,b],d)
}
