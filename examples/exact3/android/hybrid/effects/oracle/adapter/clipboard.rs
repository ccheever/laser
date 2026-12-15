use crate::ah_k as k;

#[derive(Default)]
pub(super) struct Writes {
    state: [u64; 15],
    queue: Vec<u8>,
}
impl Writes {
    pub fn observe(&mut self, mount: Mount) {
        assert!(k::ah_clipboard_observe(
            &mut self.state,
            mount.session,
            mount.generation,
            mount.lifecycle,
            mount.account
        )
        .unwrap());
    }
    pub fn push(&mut self, text: &str) {
        while k::ah_clipboard_push(&mut self.state, &mut self.queue, text.as_bytes()).unwrap() == -1
        {
            self.queue.resize(self.queue.len() + 4 + text.len(), 0);
        }
    }
    pub fn next(&mut self) -> Option<(u64, String)> {
        let mut bytes = vec![0; self.queue.len()];
        let n = k::ah_clipboard_next(&mut self.state, &self.queue, &mut bytes).unwrap();
        if n < 0 {
            return None;
        }
        bytes.truncate(n as usize);
        Some((self.active_ticket(), String::from_utf8(bytes).unwrap()))
    }
    pub fn active_ticket(&self) -> u64 {
        k::ah_clipboard_active_ticket(&self.state).unwrap()
    }
    pub fn finish(&mut self, ticket: u64, success: bool) {
        k::ah_clipboard_finish(&mut self.state, ticket, success).unwrap();
    }
}
