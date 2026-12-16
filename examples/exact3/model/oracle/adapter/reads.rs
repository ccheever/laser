/// Only the lifetime marker and the caller-owned K loan survive a call.
pub struct Reads<'a> {
    live: crate::wire::Rows,
    borrow: core::marker::PhantomData<&'a State>,
}

impl<'a> Reads<'a> {
    pub fn new(state: &'a State) -> Self {
        let mut live = crate::wire::Rows::new();
        live.state(25, state);
        live[0] = live.len() as u64;
        let n = live.len() + 64;
        live.resize(n, 0);
        Self {
            live,
            borrow: core::marker::PhantomData,
        }
    }
    pub(crate) fn invoke(
        &mut self,
        mode: u32,
        app: u32,
        item: u16,
        owner: u64,
        sequence: u64,
        payload: u64,
    ) -> crate::wire::Rows {
        loop {
            let mut m = crate::wire::Rows::new();
            m.resize(self.live.len(), 0);
            match model_k::model_ledger(
                &mut self.live,
                &mut m,
                mode,
                app,
                item.into(),
                owner,
                sequence,
                payload,
            )
            .unwrap()
            {
                0 => return m,
                1 => {
                    let n = self.live.len();
                    self.live.resize(crate::engine::grow_loan(n), 0);
                }
                status => panic!("unexpected typed input status {status}"),
            }
        }
    }
    pub fn get(&mut self, key: u16) -> i64 {
        self.invoke(0, 0, key, 0, 0, 0)[44] as i64
    }
    pub fn finish(self) -> State {
        self.live.get_state(46)
    }
}
