use crate::ffi::*;
use std::time::Instant;
fn time(v:u128)->PcTime{PcTime{lo:v as u64,hi:(v>>64) as u64}}
fn number(lo:u64,hi:u64)->u128{(u128::from(hi)<<64)|u128::from(lo)}

pub struct Profile{profile:PcProfile,data:Vec<u64>,text:Vec<u8>}
impl Default for Profile{
    fn default()->Self{
        let mut data=vec![0;115];
        Self{profile:pc_profile_new(&mut data).unwrap(),data,text:vec![]}
    }
}
impl Profile{
    fn room(&mut self,rows:usize,bytes:usize){
        self.data.resize(115+8*(self.profile.stages as usize+rows),0);
        self.text.resize(self.profile.bytes as usize+bytes,0);
    }
    pub fn record(&mut self,start:Instant,name:&'static str,substep:u32,iteration:u32,work:u64){
        let ns=time(start.elapsed().as_nanos());
        self.room(1,name.len());
        assert!(pc_profile_record(&mut self.profile,&mut self.data,&mut self.text,name.as_bytes(),substep,iteration,ns,work).unwrap());
    }
    pub fn relax(&mut self,start:Instant,refresh_ns:u128,sub:u32,[refreshed,relaxed]:[u64;2],solve:bool){
        let ns=time(start.elapsed().as_nanos());
        self.room(2,12);
        assert!(pc_profile_relax(&mut self.profile,&mut self.data,&mut self.text,ns,time(refresh_ns),sub,refreshed,relaxed,solve).unwrap());
    }
    pub fn narrow(&mut self,start:Instant,a:usize,b:usize,count:usize){
        let ns=time(start.elapsed().as_nanos());
        assert!(pc_profile_narrow(&mut self.data,a.try_into().unwrap(),b.try_into().unwrap(),count.try_into().unwrap(),ns).unwrap());
    }
    pub fn contact(&mut self,points:usize,supporting:usize){
        assert!(pc_profile_contact(&mut self.data,points.try_into().unwrap(),supporting.try_into().unwrap()).unwrap());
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
    pub fn print(&self,names:&[&str],tick_ns:u128){
        let t=pc_accounted(self.profile,&self.data).unwrap();
        for r in self.data[115..].chunks_exact(8).take(self.profile.stages as usize){
            let name=std::str::from_utf8(&self.text[r[0] as usize..(r[0]+r[1]) as usize]).unwrap();
            println!("{name} sub={} iter={} ns={} work={} calls={}",r[2],r[3],number(r[4],r[5]),r[6],r[7]);
        }
        for (i,r) in self.data[..100].chunks_exact(4).enumerate().filter(|(_,r)|r[3]!=0){
            println!("narrow {}-{} ns={} pairs={} points={}",names[i/5],names[i%5],number(r[0],r[1]),r[3],r[2]);
        }
        println!("points per patch {:?}, per solved manifold {:?}, supporting per manifold {:?}",&self.data[100..105],&self.data[105..110],&self.data[110..115]);
        println!("profile tick ns={tick_ns} accounted={}",number(t.lo,t.hi));
    }
}
