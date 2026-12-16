    fn cut(&self, region: Option<u32>) -> Option<u16> {
        Some(self.request(0,region.unwrap_or(0),region.is_none())? as u16)
    }

    fn item(&self, depth:u16, pc:usize) -> Result<Value,Trap> {
        self.local(1,depth,pc)
    }

    fn index(&self, depth:u16, pc:usize) -> Result<Value,Trap> {
        self.request(2,depth.into(),false).map(|n|Value::Number(n as f64))
            .ok_or(Trap::BadScope{pc,depth})
    }

    fn bound(&self, depth:u16, pc:usize) -> Result<Value,Trap> {
        self.local(3,depth,pc)
    }
}
