use exact_model::*;
#[derive(Clone)]
struct Echo;
impl App for Echo {
    fn initial(&self) -> State {
        State::from([(7, 0)])
    }
    fn durable_keys(&self) -> Vec<u16> {
        vec![7]
    }
    fn laws(&self, state: State) -> Result<(), String> {
        assert_eq!(state.len(), 1);
        Ok(())
    }
    fn propose(&self, input: Input, reads: &mut Reads<'_>) -> Result<Proposal, Verdict> {
        let Input::Action { action, .. } = input else {
            return Err(Verdict::AppRefused);
        };
        let source = Source {
            file: 9,
            start: 4,
            end: 5,
        };
        let mut p = Proposal::default();
        p.writes.push(Write {
            key: 7,
            value: reads.get(7).wrapping_add(action as i64),
            source,
        });
        if action == 3 {
            for ordering in [Ordering::Send(5), Ordering::Read(7)] {
                p.effects.push(Intent {
                    owner: 0,
                    kind: Kind::Durable(Recovery::Idempotent),
                    handler: 4,
                    ordering,
                    source,
                });
            }
        }
        Ok(p)
    }
}
fn main() {
    for suffix in [
        "",
        "end\nrestore\n",
        "call Boot 0 3\n",
        "call Boot 0 3\nend\nrestore\n",
    ] {
        let data = format!("exact-schedule 2 42 7\ncall Boot 0 2\n{suffix}");
        let mut m = Model::new(Echo, 100, PressMode::Posted);
        for c in Schedule::from_text(&data).unwrap().commands {
            m.step(c);
        }
        let output = trace_text(&m.records());
        println!("0 0 0 {data:?} {output:?}");
        let checkpoint = m.into_durable().to_text();
        println!("8 0 0 {data:?} {checkpoint:?}");
    }
}
