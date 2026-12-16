impl Doc {
    fn run(&mut self, op:u32, x:u64, y:u64, z:u64) -> u64 {
        let mut size=self.0.len().checked_mul(2).unwrap()+256;
        loop {
            let mut words=self.0.clone();
            words.resize(size,0);
            let answer=inline_ffi::cs_in_apply(op,x.try_into().unwrap(),y.try_into().unwrap(),z.try_into().unwrap(),&mut words).unwrap();
            if answer==u32::MAX {
                size=size.checked_mul(2).unwrap();
                continue;
            }
            assert_ne!(words[0],0);
            words.truncate(words[0] as usize);
            self.0=words;
            return answer.into();
        }
    }
}
