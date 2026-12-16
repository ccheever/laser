impl Host {
    fn issue(&mut self, shape: Shape) -> Result<u64, String> {
        loop {
            let slot = crate::k::ibx_local_ticket(&mut self.ids, false, 0).unwrap();
            match slot {
                4294967293 => {
                    self.ids.push(0);
                    self.pending.push(None);
                }
                4294967294 => panic!("attempt to add with overflow"),
                4294967295 => unreachable!(),
                _ => {
                    self.pending[slot as usize] = Some(shape);
                    return Ok(self.ids[0]);
                }
            }
        }
    }
    fn consume(&mut self, id: u64) -> Result<Shape, String> {
        let slot = crate::k::ibx_local_ticket(&mut self.ids, true, id).unwrap();
        self.pending
            .get_mut(slot as usize)
            .and_then(Option::take)
            .ok_or_else(|| "unknown or duplicate provider completion".into())
    }
    fn frame(&mut self, id: u64, payload: Result<String, String>) {
        let ok = payload.is_ok();
        let text = payload.unwrap_or_else(|e| e);
        let mut out = vec![0; text.len() + 22];
        let n = crate::k::ibx_local_reply(id, ok, text.as_bytes(), &mut out).unwrap();
        assert!(n != 0);
        out.truncate(n as usize);
        self.response = Some(String::from_utf8(out).unwrap());
    }
}

fn ibx_request_key(package: &str, operation: &str) -> String {
    let mut dst = vec![0; package.len() + operation.len() + 1];
    let n = crate::k::ibx_local_key(package.as_bytes(), operation.as_bytes(), &mut dst).unwrap();
    assert_eq!(n as usize, dst.len());
    String::from_utf8(dst).unwrap()
}
