impl LoGraph<'_> {
    fn reach(&self, name: &str) -> (Vec<String>, u64) {
        #[cfg(test)]
        if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("closure") {
            return (Vec::new(), 0);
        }
        let mut reply = vec![0; 2 + 2 * self.names.len()];
        let need =
            lo_port::ffi::lo_units_closure(&self.offsets, &self.edges, self.slot(name), &mut reply)
                .unwrap();
        assert_eq!(need, reply.len() as u64);
        let result = reply[2..2 + reply[0] as usize]
            .iter()
            .map(|&i| self.names[i as usize].to_owned())
            .collect();
        (result, reply[1])
    }
}
