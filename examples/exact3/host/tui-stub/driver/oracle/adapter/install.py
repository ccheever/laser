def install(src, span):
    path = src/"dev_driver.rs"
    s = span(path.read_text(), "fn profile_rank(", "/// Shared payload", """
use crate::tui_abi::ffi::{tui_driver_advance,tui_driver_deadline,tui_driver_profile,tui_driver_key};
fn profile_compatible(running:&str,required:&str)->bool{
    tui_driver_profile(running.as_bytes(),required.as_bytes()).unwrap()
}""")
    for old,new in [
        ("match chord.as_str() {","match tui_driver_key(chord.as_bytes()).unwrap() {"),
        ('"Control+Alt+z" =>', '1 =>'),
        ('"Control+Alt+r" =>', '2 =>'),
        ('"Control+Alt+d" =>', '3 =>'),
        ("if now >= *deadline =>", "if tui_driver_advance(1,now>=*deadline,in_interaction,false).unwrap()==1 =>"),
        ("if !in_interaction =>", "if tui_driver_advance(2,false,in_interaction,false).unwrap()==2 =>"),
        ("if !failures.is_empty() {", """let effect=tui_driver_advance(3,now>=*deadline,in_interaction,!failures.is_empty()).unwrap();
                if effect==3 {"""),
        ("} else if now >= *deadline {", "} else if effect==4 {"),
    ]:
        assert s.count(old)==1,old
        s=s.replace(old,new)
    s = span(s, "    fn next_deadline(", "    fn overlay(", """
    fn next_deadline(&self)->Option<Instant>{
        let fault=self.active_raster_kernel.as_ref().is_some_and(|k|k.has_pending_fault());
        let now=Instant::now();
        let (state,limit)=match &self.state{
            DriverState::Idle=>(0,now),
            DriverState::Staging{deadline,..}=>(1,*deadline),
            DriverState::WaitingIdle(_)=>(2,now),
            DriverState::Probation{deadline,..}=>(3,*deadline)
        };
        let toast=self.toast.as_ref().map(|(_,_,exp)|*exp);
        let end=toast.unwrap_or(now);
        let base=if state==2{now}else{limit.min(end)};
        let nanos=|t:Instant|t.saturating_duration_since(base).as_nanos().min(u64::MAX as u128) as u64;
        match tui_driver_deadline(state,fault,nanos(limit),toast.is_some(),nanos(end)).unwrap(){
            0=>None,1=>Some(now),2=>Some(limit),
            3=>Some(now+Duration::from_millis(20)),4=>toast,
            _=>unreachable!()
        }
    }""")
    path.write_text(s)
    lib=src/"lib.rs"
    lib.write_text(lib.read_text()+"\npub use tui_abi::ffi::{tui_driver_inline,tui_driver_dims};\n")
    path=src/"bin/exact_tui_stub.rs"
    s=span(path.read_text(),"fn parse_mode(","#[cfg(", """
fn parse_mode(s:&str)->Mode{
    if exact_tui_stub::tui_driver_inline(s.as_bytes()).unwrap(){Mode::Inline}else{Mode::Fullscreen}
}""")
    path.write_text(span(s,"fn parse_dims(","fn main(", """
fn parse_dims(raw:&str)->Option<(usize,usize)>{
    let mut dst=[0;2];
    exact_tui_stub::tui_driver_dims(raw.as_bytes(),&mut dst).unwrap()
        .then_some((dst[0] as usize,dst[1] as usize))
}"""))
