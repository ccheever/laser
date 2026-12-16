    fn to_open(&self) -> Vec<String> {
        let (input, pool) = bridge::view(self);
        let mut sites = vec![0; self.0.len()];
        let n = abi::cp_tabs_open(&input, &mut sites).unwrap() as usize;
        sites[..n].iter().map(|id| pool[*id as usize-1].to_owned()).collect()
    }
}
