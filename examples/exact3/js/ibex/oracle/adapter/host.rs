fn record_console() {
    let Some(left)=self.console_left else {return};
    let next=crate::k::ibx_console(left as u64,level.len() as u64,msg.len() as u64).unwrap();
    if next==u64::MAX {self.console_overflow(); return;}
    self.console_left=Some(next as usize);
    self.console_lines.push(format!("[{level}] {msg}"));
}
