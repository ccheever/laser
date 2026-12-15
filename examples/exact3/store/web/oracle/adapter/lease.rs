#[derive(Default)]
struct LeaseRegistry {
    unnamed: [u64; 4],
    named: Vec<(PathBuf, [u64; 4])>,
}
impl LeaseRegistry {
    fn find(&self, dir: &Path) -> Result<usize, usize> {
        let mut state = [0; 4];
        let mut order = 0;
        loop {
            let code = k::sw_path(&mut state, self.named.len() as u32, order).unwrap();
            let at = state[2] as usize;
            match code {
                0 => return Err(at),
                1 => order = self.named[at].0.as_path().cmp(dir) as i32,
                2 => return Ok(at),
                _ => unreachable!(),
            }
        }
    }
    fn registered(&mut self, dir: &Path) -> &mut [u64; 4] {
        if dir.as_os_str().is_empty() {
            return &mut self.unnamed;
        }
        let at = self.find(dir).expect("registered store lease");
        &mut self.named[at].1
    }
}
