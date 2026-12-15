fn through() -> Through {
    Through::Engine("the session's own engine has no platform".into())
}
fn input(verdict: Verdict) -> Answered {
    Answered::Input {
        verdict,
        through: through(),
    }
}
macro_rules! reply {
    ($host:expr,$op:expr,$kind:path) => {
        match $host.call($op)? {
            $kind(v) => v,
            _ => return Err(other()),
        }
    };
}
impl Interim {
    fn work(&self) -> Done<Pending> {
        Ok(reply!(self, Op::Outstanding, Said::Work))
    }
    fn act(&mut self, record: &Record, d: &mut u32) -> Done<Answered> {
        use Record::*;
        let t = tag(record);
        let flag = match record {
            Texts(id) => id.is_empty(),
            SetToken { range, .. } => range.is_some(),
            Relaunch => self.missing_manifest(),
            _ => false,
        };
        let next = |step, result, flag| k::se_act(t, step, result, flag).unwrap();
        let mut step = next(0, 0, flag);
        let mut node = 0;
        let mut verdict = Verdict::Accepted;
        let mut site = None;
        let mut initial = None;
        loop {
            let response = match (step, record) {
                (70, _) => {
                    return Err(explained(
                        ids::SESSION_WHY_UNANSWERED,
                        "the engine host has no publication build record; ask the web carrier",
                    ))
                }
                (71, _) => return Err(Box::new(self.about.refusal(record.verb().unwrap()))),
                (72, SetToken { name, .. }) => {
                    return Err(refuse(format!(
                        "`{name}`: use set-token web to supply a dial range"
                    )))
                }
                (73, _) => return Err(refuse("replay drafts need an iOS development host")),
                (74, _) => return Err(refuse(MANIFEST)),
                (75, Press(id) | Scroll { test_id: id, .. } | Inspect(id)) => {
                    return Err(missing(format!("no node has test id `{id}`")))
                }
                (76, Scroll { test_id, .. }) => {
                    return Err(refuse(format!(
                        "`{test_id}` must be a scroll container: {verdict:?}"
                    )))
                }
                (77, _) => return Err(refuse("clock advance refused")),
                (78, Type { test_id, .. }) => {
                    return Err(missing(format!(
                        "no eligible field has test id `{test_id}`"
                    )))
                }
                (1, State(read)) => {
                    Answered::State(reply!(self, Op::State(read.clone()), Said::State))
                }
                (2, StyleTrace { test_id, property }) => Answered::StyleTrace(
                    reply!(
                        self,
                        Op::StyleTrace {
                            target: test_id.clone(),
                            property: property.clone()
                        },
                        Said::StyleTrace
                    )
                    .map_err(missing)?,
                ),
                (3, Open(url)) => {
                    Answered::Opened(reply!(self, Op::Open(url.clone()), Said::Opened))
                }
                (
                    30,
                    Press(id)
                    | Scroll { test_id: id, .. }
                    | Texts(id)
                    | Inspect(id)
                    | Style { test_id: id, .. },
                ) => {
                    let found = self.node(id)?;
                    node = found.unwrap_or_default();
                    step = next(step, found.is_some() as u32, false);
                    continue;
                }
                (4, _) => input(reply!(
                    self,
                    Op::Input(Event::Press { node }),
                    Said::Verdict
                )),
                (5, Type { test_id, text }) => {
                    let result = match self.call(Op::Type {
                        test_id: test_id.clone(),
                        text: text.clone(),
                    })? {
                        Said::Typed(Some(secure)) => secure as u32,
                        Said::Verdict(v) => {
                            verdict = v;
                            2
                        }
                        Said::Typed(None) => 3,
                        _ => return Err(other()),
                    };
                    step = next(step, result, false);
                    continue;
                }
                (40, _) => input(Verdict::Accepted),
                (41, _) => {
                    *d = 2;
                    input(Verdict::Accepted)
                }
                (42, _) => {
                    *d = 1;
                    input(verdict)
                }
                (43, _) => Answered::Revisions,
                (44, _) => Answered::Texts(vec![]),
                (45, _) => Answered::Style(None),
                (6, _) => input(reply!(self, Op::Input(Event::Back), Said::Verdict)),
                (7, Scroll { motion, .. }) => {
                    verdict = reply!(
                        self,
                        Op::Input(Event::Scroll {
                            node,
                            motion: *motion,
                            position: None
                        }),
                        Said::Verdict
                    );
                    step = next(step, verdict as u32, false);
                    continue;
                }
                (8, Clock { by_ms }) => {
                    verdict = reply!(
                        self,
                        Op::Input(Event::Clock { by_ms: *by_ms }),
                        Said::Verdict
                    );
                    step = next(step, verdict as u32, false);
                    continue;
                }
                (33, Scroll { .. }) => {
                    let turns = reply!(self, Op::Turns(0), Said::Turns);
                    let Some(exact_engine_api::Cause::Event(Event::Scroll {
                        position: Some(position),
                        ..
                    })) = turns.last().map(|t| &t.cause)
                    else {
                        return Err(other());
                    };
                    Answered::Scrolled {
                        position: *position,
                        through: through(),
                    }
                }
                (33, Clock { .. }) => Answered::Clocked {
                    now_ms: exact_session::cli::clock_time(&reply!(
                        self,
                        Op::Turns(0),
                        Said::Turns
                    )),
                },
                (34, _) => Answered::Texts(reply!(self, Op::Screen, Said::Screen).map_err(refuse)?),
                (9, _) => Answered::Texts(
                    match reply!(self, Op::Sync(Question::Text { node }), Said::Answered) {
                        Asked::Texts(v) => v,
                        _ => return Err(other()),
                    },
                ),
                (10, _) => Answered::Url(reply!(self, Op::Url, Said::Url)),
                (11, _) => Answered::Requests(self.work()?),
                (12, _) => Answered::Cancelled(reply!(self, Op::TakeCancelled, Said::Tickets)),
                (13, Reply { capability, reply }) => {
                    let r = reply!(
                        self,
                        Op::AnswerReport {
                            capability: capability.clone(),
                            reply: reply.clone()
                        },
                        Said::DeliveryReport
                    );
                    match next(step, r.verdict as u32, r.refusal.is_some()) {
                        46 => Answered::ReplyCommitRefused {
                            cause: r.refusal.unwrap(),
                        },
                        47 => Answered::ReplyRefused {
                            cause: r.refusal.unwrap(),
                        },
                        _ => Answered::Replied(r.verdict),
                    }
                }
                (31, _) => {
                    site = Some(reply!(
                        self,
                        Op::Sync(Question::Site { node }),
                        Said::Answered
                    ));
                    step = next(step, 0, false);
                    continue;
                }
                (32, _) => {
                    let files = reply!(self, Op::Sync(Question::Sources), Said::Answered);
                    let (Some(Asked::Site(site)), Asked::Texts(files)) = (site.take(), files)
                    else {
                        return Err(other());
                    };
                    Answered::Inspected {
                        file: files
                            .get(site.source.file as usize)
                            .cloned()
                            .ok_or_else(other)?,
                        site,
                    }
                }
                (15, PublishedSite(id)) => {
                    let (file, site, source_revision) =
                        reply!(self, Op::PublishedSite(id.clone()), Said::PublishedSite)
                            .map_err(missing)?;
                    Answered::PublishedSite {
                        file,
                        site,
                        source_revision,
                    }
                }
                (18, Mounted(sites)) => {
                    Answered::Mounted(reply!(self, Op::Mounted(sites.clone()), Said::Mounted))
                }
                (
                    19,
                    MountedAt {
                        place,
                        source_revision,
                        ..
                    },
                ) => Answered::Located(reply!(
                    self,
                    Op::MountedAtRevision {
                        place: place.clone(),
                        source_revision: source_revision.clone()
                    },
                    Said::Located
                )),
                (35, _) => {
                    if self.original.is_none() {
                        let s =
                            exact_session::authored::Sources::read(&self.copy).map_err(refuse)?;
                        initial = s.app_design().map_err(refuse)?.map(|(p, text)| {
                            (
                                p.strip_prefix(s.root()).unwrap_or(p).to_owned(),
                                text.as_bytes().to_vec(),
                            )
                        });
                    }
                    step = next(step, 0, false);
                    continue;
                }
                (20, SetToken { name, value, .. }) => {
                    match self.call(Op::Sync(Question::SetToken {
                        name: name.clone(),
                        value: value.clone(),
                    }))? {
                        Said::Answered(_) => {
                            self.original = self.original.take().or(initial);
                            self.about.design =
                                exact_session_host::revision(&self.copy).map_err(internal)?;
                            Answered::TokenSet(Applied::Kept)
                        }
                        Said::Verdict(v) => {
                            return Err(refuse(format!(
                                "the token edit: the engine answered {v:?}"
                            )))
                        }
                        _ => return Err(other()),
                    }
                }
                (21, _) => self.styled(record, None, None)?.0,
                (22, Style { property, .. }) => Answered::Style(
                    exact_session::resolved(&self.scene.tables(), node, property)
                        .map_err(missing)?,
                ),
                (25, _) => {
                    self.reload(&self.source.clone())?;
                    Answered::Relaunched
                }
                (26, _) => {
                    self.call(Op::Close)?;
                    Answered::Closed
                }
                _ => return Err(other()),
            };
            return Ok(response);
        }
    }
}
