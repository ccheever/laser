use crate::engine::run;
use crate::wire::Rows;
impl Fixture {
    pub fn from_id(id: u16) -> Result<Self, String> {
        crate::engine::try_run("", 10, id as u32, 0)?;
        Ok(Self::ALL[id as usize])
    }
    pub fn setup(self) -> Vec<Command> {
        run("", 10, self as u32, 0)
            .lines()
            .map(|s| Command::from_text(s).unwrap())
            .collect()
    }
    pub fn model(self) -> Model<Self> {
        Model::new(self, 100, PressMode::Posted)
    }
    fn rows(&self) -> Rows {
        let mut m = Rows::new();
        m[16] = *self as u64;
        m
    }
}
impl App for Fixture {
    fn initial(&self) -> State {
        let mut m = self.rows();
        m.encode(22);
        m.get_state(25)
    }
    fn durable_keys(&self) -> Vec<u16> {
        let mut m = self.rows();
        m.encode(23);
        m.read(44, |s, j| s[j] as u16)
    }
    fn laws(&self, state: State) -> Result<(), String> {
        let mut m = self.rows();
        m.state(25, &state);
        m.encode(24);
        if m[1] == 0 {
            Ok(())
        } else {
            Err(run("", 29, m[1] as u32, 0))
        }
    }
    fn propose(&self, input: Input, reads: &mut Reads<'_>) -> Result<Proposal, Verdict> {
        let mut m = self.rows();
        m.state(25, reads.state);
        match input {
            Input::Action { owner, action } => m.commands(
                37,
                &[Command::Call {
                    owner,
                    action,
                    call: Call::Posted,
                }],
            ),
            Input::Completion {
                owner,
                handler,
                completion,
            } => {
                m.commands(
                    37,
                    &[Command::Deliver {
                        ticket: owner,
                        completion,
                    }],
                );
                let c = m[37] as usize;
                m[c + 4] = handler as u64;
            }
        }
        m.encode(25);
        let r = m[44] as usize;
        reads.read.extend(m.get_state(r + 2));
        match Verdict::ALL[m[r + 5] as usize] {
            Verdict::Accepted => Ok(m.get_proposal(r + 3)),
            v => Err(v),
        }
    }
}
