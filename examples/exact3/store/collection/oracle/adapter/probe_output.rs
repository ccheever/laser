use col_boundary as k;
pub(super) fn render(kind: u32, n: &[u64], parts: &[&str]) -> String {
    let mut bytes = Vec::new();
    for s in parts {
        bytes.extend(u32::try_from(s.len()).unwrap().to_be_bytes());
        bytes.extend(s.as_bytes());
    }
    let mut dst = vec![0; bytes.len() + 1024 + 20 * n.len()];
    let size = k::col_probe_format(kind, n, &bytes, &mut dst).unwrap();
    assert_ne!(size, 0, "invalid probe format {kind}");
    dst.truncate(size as usize);
    String::from_utf8(dst).unwrap()
}
impl Label {
    pub fn line(
        self,
        out: &mut impl Write,
        phase: &str,
        fields: fmt::Arguments<'_>,
    ) -> io::Result<()> {
        let line = render(
            0,
            &[self.session as u64, self.rows as u64],
            &[
                self.backend.name(),
                self.shape.name(),
                self.layout.name(),
                phase,
                self.edits,
                &fields.to_string(),
            ],
        );
        out.write_all(line.as_bytes())
    }
}
pub(super) struct Traffic(pub FileIo);
impl fmt::Display for Traffic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&render(1, &crate::store::traffic(self.0)[..6], &[]))
    }
}
impl fmt::Display for Given {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&render(
            2,
            &[
                self.puts,
                self.key_bytes,
                self.value_bytes,
                self.deletes,
                self.fields,
            ],
            &[],
        ))
    }
}
impl fmt::Display for Asked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&render(
            3,
            &[
                {
                    let mut sum = [0];
                    assert!(k::col_probe_calls(self.gets, self.ranges, &mut sum).unwrap());
                    sum[0]
                },
                self.gets,
                self.ranges,
                self.keys,
            ],
            &[],
        ))
    }
}
fn batch(index: &[u64; 5], reply: &Reply, origin: Instant) -> String {
    let mut n = [
        index[1],
        reply.reply_ns,
        0,
        0,
        0,
        0,
        ns(reply.arrival - origin),
        ns(reply.started - origin),
        0,
        reply.background_wait_ns,
        index[2],
        index[3],
    ];
    assert!(k::col_probe_times(&mut n, 0, 0).unwrap());
    for event in &reply.commit.events {
        let tag = match event.operation {
            Operation::Maintain(_) => 1,
            Operation::Commit { busy: true, .. } => 2,
            _ => 4,
        };
        assert!(k::col_probe_times(&mut n, tag, ns(event.end - event.start)).unwrap());
    }
    assert!(k::col_probe_times(&mut n, 3, 0).unwrap());
    let (offer, total) = reply.commit.totals();
    render(
        4,
        &n,
        &[
            &Traffic(total).to_string(),
            &Traffic(offer).to_string(),
            &reply.commit.given.to_string(),
            &Traffic(reply.commit.prepare_io).to_string(),
        ],
    )
}
pub(super) fn event(origin: Instant, event: &Timed) -> String {
    let (a, b) = (ns(event.start - origin), ns(event.end - origin));
    match &event.operation {
        Operation::Commit { io, busy } => render(
            5,
            &[a, b, ns(event.end - event.start), *busy as u64],
            &[&Traffic(*io).to_string()],
        ),
        Operation::Maintain(call) => render(
            6,
            &[a, b, call.io.read_calls, call.io.read_bytes],
            &[&call.to_string()],
        ),
    }
}
pub(super) fn calls(
    label: Label,
    out: &mut impl Write,
    phase: &str,
    batch: usize,
    origin: Instant,
    offset: usize,
    commit: &Commit,
) -> io::Result<()> {
    for (i, call) in commit.events.iter().enumerate() {
        let mut pair = [0; 2];
        assert!(k::col_probe_call(offset as u64, i as u64, &mut pair).unwrap());
        let line = render(
            7,
            &[batch as u64, pair[0], pair[1]],
            &[&event(origin, call)],
        );
        label.line(out, phase, format_args!("{line}"))?;
    }
    Ok(())
}
pub(super) fn pace(
    label: Label,
    out: &mut impl Write,
    width: usize,
    period: Duration,
    origin: Instant,
    replies: &[Reply],
    between: &[Between],
) -> io::Result<()> {
    let phase = |i| render(i, &[width as u64], &[]);
    let line = render(
        8,
        &[width as u64, period.as_millis().try_into().unwrap()],
        &[],
    );
    let mut totals = Totals::default();
    let mut io = FileIo::default();
    let mut ends = Vec::new();
    let mut index = [0; 5];
    let mut lines = Vec::new();
    let mut times = Vec::new();
    let mut cursor = [0; 3];
    let mut offset = 0;
    let mut request = 0;
    let mut stream = between.iter().peekable();
    let mut result = Ok(());
    loop {
        let due = stream
            .peek()
            .is_some_and(|t| k::col_probe_between(index[1], t.before_batch as u64).unwrap());
        request = k::col_probe_lines(
            &mut cursor,
            request,
            result.is_ok(),
            replies.len() as u64,
            due,
        )
        .unwrap();
        let slot = cursor[1] as usize;
        result = match request {
            0 | 7 => return result,
            1 => label.line(out, &phase(15), format_args!("{line}")),
            2 => {
                let t = stream.next().unwrap();
                debug_assert!(std::ptr::eq(t, &between[cursor[0] as usize]));
                ends.push(ns(t.event.end - origin));
                count_io(&mut io, t.event.io());
                let i = ends.len() as u64;
                let text = render(
                    9,
                    &[t.before_batch as u64, i, i],
                    &[&event(origin, &t.event)],
                );
                label.line(out, &phase(18), format_args!("{text}"))
            }
            3 => {
                let reply = &replies[slot];
                offset = ends.len();
                ends.extend(reply.commit.events.iter().map(|t| ns(t.end - origin)));
                assert!(
                    k::col_probe_window(&mut index, &ends, ns(reply.arrival - origin)).unwrap()
                );
                lines.push(batch(&index, reply, origin));
                times.push(reply.reply_ns);
                label.line(out, &phase(16), format_args!("{}", lines[slot]))
            }
            4 => {
                let commit = &replies[slot].commit;
                totals.add(commit);
                calls(
                    label,
                    out,
                    &phase(17),
                    index[1] as usize,
                    origin,
                    offset,
                    commit,
                )
            }
            5 => {
                let i = cursor[2] as u32;
                let rank = k::col_probe_rank(&times, i).unwrap();
                let text = render(10 + i, &[], &[lines[rank as usize].as_str()]);
                label.line(out, &phase(19), format_args!("{text}"))
            }
            6 => {
                let text = render(
                    14,
                    &[index[1]],
                    &[
                        &totals.given.to_string(),
                        &Traffic(totals.io).to_string(),
                        &Traffic(io).to_string(),
                    ],
                );
                label.line(out, &phase(20), format_args!("{text}"))
            }
            _ => unreachable!(),
        };
    }
}
