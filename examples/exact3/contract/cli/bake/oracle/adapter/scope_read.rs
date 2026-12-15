fn cut(&self, region: Option<u32>) -> Option<u16> {
    self.lookup(region.is_none() as u32, region.unwrap_or_default())
        .map(|x| x.try_into().unwrap())
}
fn item(&self, depth: u16, pc: usize) -> Result<Value, Trap> {
    let i = self
        .lookup(2, depth as u32)
        .ok_or(Trap::BadScope { pc, depth })?;
    let BakeFrame::Row { item, .. } = &self.frames[i as usize] else {
        unreachable!()
    };
    Ok(item.clone())
}
fn index(&self, depth: u16, pc: usize) -> Result<Value, Trap> {
    self.lookup(3, depth as u32)
        .map(|i| Value::Number(i as f64))
        .ok_or(Trap::BadScope { pc, depth })
}
fn bound(&self, depth: u16, pc: usize) -> Result<Value, Trap> {
    let i = self
        .lookup(4, depth as u32)
        .ok_or(Trap::BadScope { pc, depth })?;
    let BakeFrame::Bound { value, .. } = &self.frames[i as usize] else {
        unreachable!()
    };
    Ok(value.clone())
}
