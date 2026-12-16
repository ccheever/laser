"""Reserve unreachable words in the disposable model to force a real short call."""
def pad(root):
    engine=root/'model/src/engine.rs'
    text=engine.read_text()
    anchor='        loop {\n            let mut scratch = Rows::new();'
    assert text.count(anchor)==1
    engine.write_text(text.replace(anchor,'''        let padded = mode == 2 && std::env::var_os("MODEL_PAD").is_some();
        if padded {
            assert_eq!(grow_loan(1 << 31), u32::MAX as usize);
            assert_eq!(grow_loan(u32::MAX as usize - 1), u32::MAX as usize);
            // Reserve the tail as already consumed. All existing links stay intact.
            self.live.resize(1 << 23, 0);
            self.live[0] = self.live.len() as u64;
        }
        loop {
            if padded { eprintln!("loan {}", self.live.len()); }
            let mut scratch = Rows::new();'''))
