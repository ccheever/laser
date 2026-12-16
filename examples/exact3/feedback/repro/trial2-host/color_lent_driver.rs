#[path="color_lent.rs"] mod color;
use color::host::{Host,parses};
struct H{calls:u32,seen:Vec<u8>}
impl Host for H{ type Error=();
 fn parse_light_dark(&mut self,t:&[u8])->Result<bool,()>{self.calls+=1;self.seen=t.to_vec();Ok(t.starts_with(b"light-dark("))}}
fn main(){let mut h=H{calls:0,seen:vec![]};
 let s=b"  light-dark(red, blue)";
 println!("{:?} {:?} {:?} calls={} seen={}",parses(&mut h,s,2),parses(&mut h,s,0),parses(&mut h,s,99),h.calls,String::from_utf8_lossy(&h.seen));}
