fn read_u8() {
    Ok(self.ibx_step(0, 0)?.value as u8)
}
fn read_count() {
    Ok(self.ibx_step(1, 0)?.value as usize)
}
fn read_number() {
    Ok(f64::from_bits(self.ibx_step(2, 0)?.value))
}
fn read_str() {
    let before = self.0;
    let step = self.ibx_step(3, 0)?;
    Ok(std::str::from_utf8(&before[4..step.used as usize]).expect("K checked UTF-8"))
}
fn read_list_len() {
    Ok(self.ibx_step(4, 0)?.value as usize)
}
fn read_value_tag() {
    Ok(self.ibx_step(5, depth)?.value as u8)
}
