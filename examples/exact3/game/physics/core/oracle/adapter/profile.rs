use crate::ffi::*;
// Both profiles of the pinned game workspace enable overflow checks.
// The independent matrix passes pc_wrapping with -C overflow-checks=no.
const CHECKED:bool=!cfg!(pc_wrapping);
use std::time::Instant;
fn time(v:u128)->PcTime{PcTime{lo:v as u64,hi:(v>>64) as u64}}
fn number(lo:u64,hi:u64)->u128{(u128::from(hi)<<64)|u128::from(lo)}

pub struct Profile{profile:PcProfile,data:Vec<u64>,text:Vec<u8>}
impl Default for Profile{
    fn default()->Self{
        let mut data=vec![0;pc_profile_request(PcProfile::default(),0,0).unwrap().words as usize];
        Self{profile:pc_profile_new(&mut data).unwrap(),data,text:vec![]}
    }
}
impl Profile{
    fn request(&mut self,start:Instant,op:u32,size:usize)->PcTime{
        let r=pc_profile_request(self.profile,op,size.try_into().unwrap()).unwrap();
        assert!(r.sample);
        let ns=time(start.elapsed().as_nanos());
        self.data.resize(r.words as usize,0);
        self.text.resize(r.bytes as usize,0);
        ns
    }
    pub fn record(&mut self,start:Instant,name:&'static str,substep:u32,iteration:u32,work:u64){
        let ns=self.request(start,1,name.len());
        assert!(pc_profile_record(CHECKED,&mut self.profile,&mut self.data,&mut self.text,name.as_bytes(),substep,iteration,ns,work).unwrap());
    }
    pub fn relax(&mut self,start:Instant,refresh_ns:u128,sub:u32,[refreshed,relaxed]:[u64;2],solve:bool){
        let ns=self.request(start,2,0);
        assert!(pc_profile_relax(CHECKED,&mut self.profile,&mut self.data,&mut self.text,ns,time(refresh_ns),sub,refreshed,relaxed,solve).unwrap());
    }
    pub fn narrow(&mut self,start:Instant,a:usize,b:usize,count:usize){
        let ns=self.request(start,3,0);
        assert!(pc_profile_narrow(CHECKED,&mut self.data,a as u64,b as u64,count as u64,ns).unwrap());
    }
    pub fn contact(&mut self,points:usize,supporting:usize){
        assert!(pc_profile_contact(CHECKED,&mut self.data,points as u64,supporting as u64).unwrap());
    }
    pub fn check_pile(&self,manifolds:u64,points:u64,coordinates:u64){
        match pc_check_pile(self.profile,&self.data,&self.text,manifolds,points,coordinates).unwrap(){
            0=>(),
            1=>panic!("solved manifold count"),
            2=>panic!("solved point count"),
            code=>{
                let name=["velocity","refresh","relax"][((code-3)%3) as usize];
                let sub=(code-3)/3;
                panic!("{name} pass {sub} must account for every coordinate");
            }
        }
    }
    #[cfg(test)]
    pub fn check_readings(&self) {
        assert_eq!(self.profile.stages,0);
        let t=pc_accounted(self.profile,&self.data).unwrap();
        assert_eq!((t.lo,t.hi),(0,0));
    }
    pub fn print(&self,names:&[&str],tick_ns:u128){
        let t=pc_accounted(self.profile,&self.data).unwrap();
        let mut cursor=0;
        loop{
            let line=pc_profile_line(self.profile,&self.data,cursor).unwrap();
            let (at,a,b)=(line.at as usize,line.a as usize,line.b as usize);
            let r=&self.data[at..];
            match line.tag{
                1=>{
                    let name=std::str::from_utf8(&self.text[a..b]).unwrap();
                    println!("{name} sub={} iter={} ns={} work={} calls={}",r[2],r[3],number(r[4],r[5]),r[6],r[7]);
                }
                2=>println!("narrow {}-{} ns={} pairs={} points={}",names[a],names[b],number(r[0],r[1]),r[3],r[2]),
                3=>println!("points per patch {:?}, per solved manifold {:?}, supporting per manifold {:?}",&self.data[at..a],&self.data[a..b],&self.data[b..b+5]),
                4=>{println!("profile tick ns={tick_ns} accounted={}",number(t.lo,t.hi));return;}
                _=>unreachable!()
            }
            cursor=line.next;
        }
    }
}
