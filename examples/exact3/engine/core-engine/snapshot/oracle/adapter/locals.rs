    fn cut(&self, region: Option<u32>) -> Option<u16> {
        Some(self.request(0,region.unwrap_or(0),region.is_none())? as u16)
    }

    fn item(&self, depth:u16, pc:usize) -> Result<Value,Trap> {
        match self.source_frame(1,depth.into()) {
            Some(DevFrame::Row{item,..}) => Ok(item.clone()),
            _ => Err(Trap::BadScope{pc,depth}),
        }
    }

    fn index(&self, depth:u16, pc:usize) -> Result<Value,Trap> {
        self.request(2,depth.into(),false).map(|n|Value::Number(n as f64))
            .ok_or(Trap::BadScope{pc,depth})
    }

    fn bound(&self, depth:u16, pc:usize) -> Result<Value,Trap> {
        match self.source_frame(3,depth.into()) {
            Some(DevFrame::Bound{value,..}) => Ok(value.clone()),
            _ => Err(Trap::BadScope{pc,depth}),
        }
    }
}
