    pub fn fill(&mut self,s:&str){
        let mut units=vec![0;s.len()];
        self.bytes.resize(s.len()+1,0);
        let result=k::ct_fill(s.as_bytes(),&mut units,&mut self.bytes).unwrap();
        assert_ne!(result,u64::MAX);
        self.units.clear();
        self.units.extend(units[..result as u32 as usize].iter().map(|&x|u16::try_from(x).unwrap()));
        self.bytes.truncate((result>>32) as usize);
    }
    pub fn byte(&self,index:CFIndex)->usize{
        k::ct_byte(&self.bytes,self.units.len() as u32,index as i64).unwrap() as usize
    }
    pub fn unit(&self,byte:usize)->CFIndex{
        k::ct_unit(&self.bytes,self.units.len() as u32,byte as u64).unwrap() as CFIndex
    }
}
pub(crate) mod k { include!(concat!(env!("CT_ABI"),"/ct.rs")); }
