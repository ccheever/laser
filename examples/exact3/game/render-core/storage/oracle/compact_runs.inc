// Same sorted 64-bit holes as K, using Rust's vector shifts.
#[derive(Default)]
pub(crate) struct Runs {free: Vec<u64>, pub high:u32}
impl Runs {
    pub fn above(high:u32)->Self {Self{high,..Self::default()}}
    pub fn take(&mut self,count:u32)->u32{
        if let Some(i)=self.free.iter().position(|&word|word as u32>=count){
            let first=(self.free[i]>>32) as u32;
            let len=self.free[i] as u32;
            if len==count {self.free.remove(i);}
            else {self.free[i]=(u64::from(first+count)<<32)|u64::from(len-count);}
            first
        } else {
            let first=self.high;
            self.high+=count;
            first
        }
    }
    pub fn give(&mut self,mut first:u32,count:u32){
        let mut end=first+count;
        let mut i=self.free.partition_point(|&x|(x>>32)<u64::from(first));
        if i>0 {
            let word=self.free[i-1];
            if (word>>32) as u32+word as u32==first{
                i-=1;
                self.free.remove(i);
                first=(word>>32) as u32;
            }
        }
        if i<self.free.len()&&(self.free[i]>>32) as u32==end {
            end+=self.free.remove(i) as u32;
        }
        if end==self.high{self.high=first;}
        else{self.free.insert(i,(u64::from(first)<<32)|u64::from(end-first));}
    }
}
