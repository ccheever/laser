use crate::fixtures::Fixture;
use core::str::FromStr;

#[derive(Clone)]
pub struct Model<A: App> {
    app: A,
    namespace: u64,
    press: PressMode,
    // Only carrier inputs and the last owned reply survive a call.
    inputs: Vec<Command>,
    last: Observation,
    #[cfg(test)]
    pub(crate) fault: Option<Fault>,
}

impl Model<Fixture> {
    pub fn new(app: Fixture, session: u64, press: PressMode) -> Self {
        let data = Schedule {
            scenario: app as u16,
            seed: 0,
            commands: vec![],
        }
        .to_text();
        let last = observation(&run(&data, 11, press as u32, session));
        Self {
            app,
            namespace: session,
            press,
            inputs: vec![],
            last,
            #[cfg(test)]
            fault: None,
        }
    }
    fn output(&self, mode: u32) -> String {
        let schedule = Schedule {
            scenario: self.app as u16,
            seed: 0,
            commands: self.inputs.clone(),
        };
        let press = self.press as u32;
        #[cfg(test)]
        let press = press + self.fault.map_or(0, |f| 2 * (f as u32 + 1));
        run(&schedule.to_text(), mode, press, self.namespace)
    }
    pub fn capability(&self, ticket: Ticket) -> Option<Capability> {
        let mut rows = crate::wire::Rows::new();
        rows.caps(26, &self.last.capabilities);
        rows[43] = ticket;
        rows.encode(27);
        if rows[44] == 0 {
            return None;
        }
        let c = rows.get_cap(rows[44] as usize + 1).work.identity;
        Some(Capability {
            ticket: c.ticket,
            session: c.session,
            generation: c.generation,
            owner: c.owner,
            kind: c.kind,
        })
    }
    pub fn deliver(&mut self, c: Capability, completion: Completion) -> Verdict {
        let ticket = c.ticket;
        self.step(if c.session == self.last.session {
            Command::Deliver { ticket, completion }
        } else {
            Command::ForeignDelivery {
                ticket,
                completion,
                session: c.session,
            }
        })
        .verdict
    }
    pub fn into_durable(self) -> DurableState {
        DurableState::from_text(&self.output(8)).unwrap()
    }
    pub fn from_durable(app: Fixture, d: DurableState, press: PressMode) -> Self {
        let mut model = Self::new(app, d.session, press);
        model.step(Command::RestoreFrom(Box::new(d)));
        model
    }
}
impl DoorSubject for Model<Fixture> {
    fn step(&mut self, c: Command) -> Response {
        self.inputs.push(c);
        let result = self.output(7);
        let (snapshots, trace) = result.split_once("---\n").unwrap();
        let mut obs = snapshots.trim_end().rsplit("\n\n");
        self.last = observation(obs.next().unwrap());
        let r = parse_trace(trace).unwrap().pop().unwrap();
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
        waited.reverse();
        Response {
            verdict: r.verdict,
            records: vec![r],
            observation: self.observe(),
            waited,
        }
    }
    fn records(&self) -> Vec<Record> {
        parse_trace(&self.output(0)).unwrap()
    }
    fn observe(&self) -> Observation {
        self.last.clone()
    }
    fn state_key(&self) -> Vec<u8> {
        self.output(9).into_bytes()
    }
}
