use super::*;

enum Loan<'a> {
    New(&'a Hosts, &'a Path, &'a Path),
    Held(&'a mut dyn Host),
}
struct Worker<'a> {
    loan: Loan<'a>,
    acquired: Option<Copy>,
    scenario: &'a Scenario,
    input: Option<&'a Input>,
}

impl<'a> Worker<'a> {
    fn host(&mut self) -> &mut dyn Host {
        match &mut self.loan {
            Loan::New(..) => self.acquired.as_deref_mut().unwrap(),
            Loan::Held(c) => *c,
        }
    }
    fn run(mut self, mode: u64, keep: bool) -> (Result<Made, Refused>, Option<Copy>) {
        let sc = self.scenario;
        let mut s = [0u64; 14];
        s[SW_MODE] = mode;
        s[SW_PREFIX] = self.input.map_or(sc.prefix.len() as u64, |_| 1);
        s[SW_READS] = sc.reads.len() as u64;
        s[SW_FIXTURES] = sc.fixture.len() as u64;
        s[SW_KEEP] = keep.into();
        let mut design = String::new();
        let mut output = Preview {
            url: String::new(),
            seen: vec![],
        };
        let mut work: Vec<Work<exact_session_host::CapabilityInfo>> = vec![];
        let mut answer = None;
        let mut detail = String::new();
        let mut context = String::new();
        let mut opened = String::new();
        let mut x = 0;
        let mut y = 0;
        let empty = &[][..];
        let mut fields = [empty; 4];
        loop {
            let [m, u, v, t] = fields;
            let pc = if fields.iter().any(|b| !fits(b.len())) {
                ffi::studio_worker(&mut s, 2, 0, empty, empty, empty, empty)
            } else {
                ffi::studio_worker(&mut s, x, y, m, u, v, t)
            }
            .unwrap();
            fields = [empty; 4];
            (x, y) = (0, 0);
            let input = |i: usize| self.input.unwrap_or_else(|| &sc.prefix[i]);
            let read = || &sc.reads[index(s[SW_READ])];
            let record = match pc {
                1 | 2 => {
                    let result = if s[SW_ERROR] == 0 {
                        Ok(Made {
                            design,
                            preview: output,
                        })
                    } else {
                        let why = if s[SW_ERROR] == 10 { &opened } else { &detail };
                        Err(refuse(
                            u32::try_from(s[SW_ERROR]).unwrap(),
                            &sc.name,
                            &context,
                            why,
                            0,
                        ))
                    };
                    return (result, self.acquired);
                }
                10 => {
                    let Loan::New(hosts, app, dir) = self.loan else {
                        unreachable!()
                    };
                    match hosts.launch(&sc.host, app, dir) {
                        Ok(c) => {
                            self.acquired = Some(c);
                            x = 1;
                        }
                        Err(e) => {
                            detail = e;
                            context = sc.host.clone();
                        }
                    }
                    continue;
                }
                11 => Record::Open(sc.url.clone()),
                12 => Record::Requests,
                13 => {
                    let w = &work[index(s[SW_WORK])];
                    let a = &sc.fixture[index(s[SW_MATCH])];
                    fields = [
                        w.method.as_bytes(),
                        w.url.as_bytes(),
                        a.method.as_bytes(),
                        a.url.as_bytes(),
                    ];
                    x = match a.reply {
                        Reply::Response { .. } => 0,
                        Reply::Failed(_) => 1,
                    };
                    continue;
                }
                14 | 15 => {
                    let capability = work[index(s[SW_WORK])].capability.clone();
                    let reply = match (pc, &sc.fixture[index(s[SW_MATCH])].reply) {
                        (14, Reply::Response { status, body }) => Completion::Response {
                            status: *status,
                            headers: vec![],
                            body: body.as_bytes().to_vec(),
                        },
                        (15, Reply::Failed(msg)) => Completion::Failed {
                            kind: FailureKind::Network,
                            message: msg.clone(),
                        },
                        _ => unreachable!(),
                    };
                    Record::Reply { capability, reply }
                }
                16 => {
                    x = match input(index(s[SW_INPUT])) {
                        Input::Press(_) => 0,
                        Input::Type { .. } => 1,
                        Input::Back => 2,
                    };
                    continue;
                }
                17..=19 => match (pc, input(index(s[SW_INPUT]) - 1).clone()) {
                    (17, Input::Press(id)) => Record::Press(id),
                    (18, Input::Type { test_id, text }) => Record::Type { test_id, text },
                    (19, Input::Back) => Record::Back,
                    _ => unreachable!(),
                },
                20 => {
                    let key = &self.host().about().design;
                    if fits(key.len()) {
                        design = key.clone();
                    } else {
                        x = 2;
                    }
                    continue;
                }
                21 => Record::Url,
                22 => {
                    x = match read() {
                        Read::Texts(_) => 0,
                        Read::Style { .. } => 1,
                    };
                    continue;
                }
                23 | 24 => match (pc, read().clone()) {
                    (23, Read::Texts(id)) => Record::Texts(id),
                    (24, Read::Style { test_id, property }) => Record::Style { test_id, property },
                    _ => unreachable!(),
                },
                26 => {
                    close(self.acquired.take().unwrap());
                    continue;
                }
                27 => {
                    output
                        .seen
                        .push(match (read().clone(), answer.take().unwrap()) {
                            (Read::Texts(test_id), Answered::Texts(texts)) => {
                                Seen::Texts { test_id, texts }
                            }
                            (Read::Style { test_id, property }, Answered::Style(value)) => {
                                Seen::Style {
                                    test_id,
                                    property,
                                    value,
                                }
                            }
                            _ => unreachable!(),
                        });
                    continue;
                }
                28 => {
                    let Some(Answered::Url(url)) = answer.take() else {
                        unreachable!()
                    };
                    output.url = url;
                    continue;
                }
                _ => unreachable!("worker {pc}"),
            };
            context = format!("{record:?}");
            match self.host().send(record).result {
                Err(d) => {
                    detail = d.message;
                    x = 8;
                }
                Ok(value) => {
                    x = match &value {
                        Answered::Opened(Ok(_)) => 1,
                        Answered::Requests(rows) => {
                            y = rows.len() as u64;
                            2
                        }
                        Answered::Url(_) => 3,
                        Answered::Texts(_) => 4,
                        Answered::Style(_) => 5,
                        Answered::Input { verdict, .. } | Answered::Replied(verdict) => {
                            detail = format!("{verdict:?}");
                            y = *verdict as u64;
                            7
                        }
                        _ => 6,
                    };
                    if pc == 11 {
                        opened = format!("{value:?}");
                    }
                    match value {
                        Answered::Requests(rows) => work = rows,
                        other => answer = Some(other),
                    }
                }
            }
        }
    }
}

pub(super) fn launch(
    hosts: &Hosts,
    sc: &Scenario,
    app: &Path,
    dir: &Path,
    mode: u64,
    keep: bool,
) -> (Result<Made, Refused>, Option<Copy>) {
    Worker {
        loan: Loan::New(hosts, app, dir),
        acquired: None,
        scenario: sc,
        input: None,
    }
    .run(mode, keep)
}
pub(super) fn interaction(c: &mut dyn Host, sc: &Scenario, input: &Input) -> Result<Made, Refused> {
    Worker {
        loan: Loan::Held(c),
        acquired: None,
        scenario: sc,
        input: Some(input),
    }
    .run(3, false)
    .0
}
pub(super) fn preview(c: &mut dyn Host, sc: &Scenario) -> Result<Made, Refused> {
    Worker {
        loan: Loan::Held(c),
        acquired: None,
        scenario: sc,
        input: None,
    }
    .run(4, false)
    .0
}
