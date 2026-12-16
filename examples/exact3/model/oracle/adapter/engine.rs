use crate::fixtures::Fixture;
use crate::wire::Rows;
use core::str::FromStr;

#[derive(Clone)]
pub struct Model<A: App> {
    // Only opaque K storage survives a call. Rust never updates its contents.
    live: Rows,
    app: core::marker::PhantomData<A>,
    #[cfg(test)]
    pub(crate) fault: Option<Fault>,
}

impl Model<Fixture> {
    pub fn new(app: Fixture, session: u64, press: PressMode) -> Self {
        let mut m = Self {
            live: Rows::session(),
            app: core::marker::PhantomData,
            #[cfg(test)]
            fault: None,
        };
        m.invoke(1, "", app as u32, press as u32, session, 0, 0, 0);
        m
    }
    fn invoke(
        &mut self,
        mode: u32,
        data: &str,
        app: u32,
        press: u32,
        ns: u64,
        generation: u64,
        owner: u64,
        kind: u32,
    ) -> String {
        self.execute(mode, data, app, press, ns, generation, owner, kind, None)
    }
    fn execute(
        &mut self,
        mode: u32,
        data: &str,
        app: u32,
        press: u32,
        ns: u64,
        generation: u64,
        owner: u64,
        kind: u32,
        image: Option<&Command>,
    ) -> String {
        loop {
            let mut scratch = Rows::new();
            if let Some(command) = image {
                scratch.resize(self.live[0] as usize, 0);
                scratch.commands(37, std::slice::from_ref(command));
                scratch[0] = scratch.len() as u64;
            }
            let size = scratch.len().max(self.live.len());
            scratch.resize(size, 0);
            let mut dst = vec![0; self.live.len()];
            let code = {
                #[cfg(test)]
                let fault = self.fault.map(|f| f as u32 + 1);
                #[cfg(not(test))]
                let fault: Option<u32> = None;
                if let Some(f) = fault {
                    model_k::faulty::model_fault_session(
                        &mut self.live,
                        &mut scratch,
                        data.as_bytes(),
                        &mut dst,
                        mode,
                        f,
                        press,
                        ns,
                        generation,
                        owner,
                        kind,
                    )
                    .unwrap()
                } else {
                    model_k::model_session(
                        &mut self.live,
                        &mut scratch,
                        data.as_bytes(),
                        &mut dst,
                        mode,
                        app,
                        press,
                        ns,
                        generation,
                        owner,
                        kind,
                    )
                    .unwrap()
                }
            };
            if code >> 32 == 1 {
                let n = self.live.len();
                assert!(n < 8_388_608, "session loan limit");
                self.live.resize(n * 2, 0);
                continue;
            }
            assert_eq!(code >> 32, 0, "session mode {mode} {data}");
            if mode == 8 || mode == 0 {
                // Consume and history return typed rows even when a saved
                // image no longer passes the external checkpoint parser.
                self.live = scratch;
            }
            dst.truncate(code as u32 as usize);
            return String::from_utf8(dst).unwrap();
        }
    }
    fn query(&self, mode: u32, arg: u64) -> String {
        self.clone().invoke(mode, "", 0, 0, arg, 0, 0, 0)
    }
    pub fn capability(&self, ticket: Ticket) -> Option<Capability> {
        let reply = self.query(4, ticket);
        if reply.is_empty() {
            return None;
        }
        let c = work(&mut reply.split_whitespace()).identity;
        Some(Capability {
            ticket: c.ticket,
            session: c.session,
            generation: c.generation,
            owner: c.owner,
            kind: c.kind,
        })
    }
    pub fn deliver(&mut self, c: Capability, completion: Completion) -> Verdict {
        let command = Command::Deliver {
            ticket: c.ticket,
            completion,
        };
        self.invoke(
            3,
            &command.to_text(),
            0,
            0,
            c.session,
            c.generation,
            c.owner,
            Rows::kind_tag(c.kind) as u32,
        );
        self.live.current().verdict
    }
    pub fn into_durable(mut self) -> DurableState {
        self.invoke(8, "", 0, 0, 0, 0, 0, 0);
        self.live.saved_durable()
    }
    pub fn from_durable(app: Fixture, d: DurableState, press: PressMode) -> Self {
        let mut model = Self::new(app, d.session, press);
        model.step(Command::RestoreFrom(Box::new(d)));
        model
    }
}
impl DoorSubject for Model<Fixture> {
    fn step(&mut self, c: Command) -> Response {
        let snapshots = if matches!(c, Command::RestoreFrom(_)) {
            self.execute(14, "", 0, 0, 0, 0, 0, 0, Some(&c))
        } else {
            self.invoke(2, &c.to_text(), 0, 0, 0, 0, 0, 0)
        };
        let r = self.live.current();
        let mut obs = snapshots.trim_end().rsplit("\n\n");
        let last = observation(obs.next().unwrap());
        let mut waited = r
            .waited
            .iter()
            .rev()
            .map(|w| Response {
                verdict: w.verdict,
                observation: observation(obs.next().unwrap()),
                records: vec![w.clone()],
                waited: vec![],
            })
            .collect::<Vec<_>>();
        assert!(obs.next().is_none());
        waited.reverse();
        Response {
            verdict: r.verdict,
            records: vec![r],
            observation: last,
            waited,
        }
    }
    fn records(&self) -> Vec<Record> {
        let mut view = self.clone();
        view.invoke(0, "", 0, 0, 0, 0, 0, 0);
        view.live.get_records(34)
    }
    fn observe(&self) -> Observation {
        observation(&self.query(11, 0))
    }
    fn state_key(&self) -> Vec<u8> {
        self.query(9, 0).into_bytes()
    }
}
