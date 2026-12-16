// Feed the original and installed CPAL start methods the same completions.
extern crate self as cpal;
mod k {include!(concat!(env!("PORT"),"/native/port.rs"));}
use std::cell::Cell;
use std::fmt::{Display,Formatter,Write};
thread_local!{
    static FLAGS:Cell<u32>=Cell::new(0);
    static LOST:Cell<u32>=Cell::new(0);
}
fn flags()->u32{FLAGS.get()}
fn fails(n:u32)->bool{flags()%8==n}
fn none()->String{"missing".into()}
struct Host;
fn default_host()->Host{Host}
impl Host {
    fn default_output_device(self)->Option<Device>{(!fails(0)).then_some(Device)}
}
struct Device;
impl Device{
    fn default_output_config(&self)->Result<Config,Error>{
        if fails(1){Err(Error)}else{Ok(Config)}
    }
}
enum SampleFormat{F32,I16,Other}
impl Display for SampleFormat{
    fn fmt(&self,f:&mut Formatter)->std::fmt::Result{write!(f,"custom-{}",flags())}
}
struct Config;
impl Config {
    fn sample_rate(&self)->u32{flags()>>4}
    fn channels(&self)->u16{1+(flags()%8) as u16}
    fn sample_format(&self)->SampleFormat{
        match (flags()>>12)%3{0=>SampleFormat::F32,1=>SampleFormat::I16,_=>SampleFormat::Other}
    }
}
struct Stream(usize);
impl Stream{
    fn play(&self)->Result<(),Error>{if fails(4){Err(Error)}else{Ok(())}}
}
struct Error;
impl Display for Error{
    fn fmt(&self,f:&mut Formatter)->std::fmt::Result{write!(f,"Échec ({}) {}",flags(),"z".repeat((flags()%300) as usize))}
}
enum ErrorKind{Xrun,RealtimeDenied,Other}
impl Error{
    fn kind(&self)->ErrorKind{
        match (flags()>>17)%3{0=>ErrorKind::Xrun,1=>ErrorKind::RealtimeDenied,_=>ErrorKind::Other}
    }
}
#[derive(Debug,Clone,Copy)]
struct Format{rate:u32,channels:u16}
type Make=Box<dyn FnOnce(Format)->Result<(),String>>;
type Lost=Box<dyn FnMut()>;
fn build<T>(_:&Device,_:&Config,_:(),mut error:impl FnMut(Error))->Result<Stream,Error>{
    error(Error);
    if fails(3){Err(Error)}else{Ok(Stream(std::mem::size_of::<T>()))}
}
// METHODS
fn main(){
    let mut trace=String::new();
    let mut state=2381u32;
    for i in 0..8192 {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        FLAGS.set(state);
        let mut results=vec![];
        for start in [stock,candidate]{
            LOST.set(0);
            let make:Make=Box::new(|f|{
                assert_eq!((f.rate,f.channels),(Config.sample_rate(),Config.channels()));
                if fails(2){Err("make".into())}else{Ok(())}
            });
            let value=start(make,Box::new(||LOST.set(LOST.get()+1)));
            results.push((value.map(|(s,f)|(s.0,f.rate,f.channels)),LOST.get()));
        }
        assert_eq!(results[0],results[1],"{i} {state}");
        writeln!(trace,"{i} {state} {:?}",results[0]).unwrap();
    }
    println!("{}",trace.lines().count());
}
