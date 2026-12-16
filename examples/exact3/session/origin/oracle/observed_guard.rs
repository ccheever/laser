struct Prepared(bool);
impl Prepared { fn has_app_sources(&self)->bool{self.0} }
struct Carriers{module:Option<u32>}
fn open(prepared:Prepared,carriers:Carriers)->Result<u32,String>{
    include!("guard.rs")
}
fn main(){
    for sources in [false,true]{
        for module in [false,true]{
            let result=open(Prepared(sources),Carriers{module:module.then_some(1)});
            println!("{sources}\t{module}\t{}",result.err().unwrap_or_else(|| "-".into()));
        }
    }
}
