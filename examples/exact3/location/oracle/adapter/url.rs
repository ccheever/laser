use crate::{Reason, Refusal};
use alloc::{string::String, vec};

fn run(op:u32,raw:&str,key:&str,config:&str)->Result<Option<String>, Refusal>{
    let mut size=256+32*(raw.len()+key.len()+config.len());
    loop {
        let mut words=vec![0u32;size];
        let result=loc_k::ffi::loc_run(&mut words,op,raw.as_bytes(),key.as_bytes(),config.as_bytes()).unwrap();
        if words[1]!=0 {size*=2;continue}
        let text=|h:u32|{
            let i=h as usize;
            String::from_utf8(words[i+1..i+1+words[i] as usize].iter().map(|&n|n as u8).collect()).unwrap()
        };
        if words[2]!=0 {
            assert_eq!(words[2],9);
            let fix=match text(words[4]).as_str(){
                s@"a path parameter cannot be empty, `.` or `..`"=>{let _=s; "a path parameter cannot be empty, `.` or `..`"},
                other=>panic!("unexpected segment diagnostic {other}"),
            };
            return Err(Refusal{reason:Reason::Type,detail:text(words[3]),fix});
        }
        return Ok((result!=0).then(||text(result)))
    }
}
fn one(op:u32,s:&str)->String{run(op,s,"","").unwrap().unwrap()}
pub fn canonical(s:&str)->String{one(0,s)}
pub fn fragment_of(s:&str)->String{one(1,s)}
pub fn encode_fragment(s:&str)->String{one(2,s)}
pub fn location_of(s:&str)->String{one(3,s)}
pub fn protocol_location_of(href:&str,protocol:&str,template:&str)->Option<String>{run(4,href,protocol,template).unwrap()}
pub fn encode_uri_component(s:&str)->String{one(5,s)}
pub fn encode_route_segment(s:&str)->Result<String,Refusal>{run(6,s,"","").map(Option::unwrap)}
pub fn fragment_id(s:&str)->Option<String>{run(7,s,"","").unwrap()}
pub fn decode_url(s:&str,plus:bool)->String{one(8+plus as u32,s)}
pub fn search_param_url(s:&str,key:&str)->String{run(10,s,key,"").unwrap().unwrap()}
