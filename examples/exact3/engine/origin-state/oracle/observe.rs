// Wrap Shape::apply only in the scratch recording build. Keep the original
// body (renamed observed_apply), including private cache and cost updates.
impl Shape {
    pub fn apply(self, run: &mut Run, steps: &[Step]) -> Moved {
        let before = run.clone();
        let moved = self.observed_apply(run, steps);
        let mut words = vec![
            self.limit.to_string(),
            self.projected
                .map_or(0, |(o, _)| if o.descending { 2 } else { 1 })
                .to_string(),
        ];
        let text = |s: &str| {
            format!(
                "x{}",
                s.as_bytes()
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>()
            )
        };
        let row = |r: &Value| {
            let Value::Record(f) = r else { panic!() };
            f.iter()
                .map(|v| text(v.as_str().unwrap()))
                .collect::<Vec<_>>()
                .join(",")
        };
        let describe = |r: &Run| {
            let mut rows = vec![
                match &r.frontier {
                    Frontier::Open => "-".into(),
                    Frontier::Key(k) => text(k),
                    Frontier::Projected { cutoff, .. } => cutoff
                        .as_ref()
                        .map_or_else(|| "-".into(), |f| row(&Value::Record(f.clone()))),
                },
                r.shown(usize::MAX).len().to_string(),
            ];
            rows.extend(r.rows.iter().map(row));
            rows.join(" ")
        };
        words.push(describe(&before));
        words.push("|".into());
        for s in steps {
            words.push(match s {
                Step::Add(r) => format!("1,{}", row(r)),
                Step::Put(r) => format!("2,{}", row(r)),
                Step::Set(k, f, _) => format!(
                    "3,{},{}",
                    text(k),
                    f.iter()
                        .map(|(i, v)| format!("{i},{}", text(v.as_str().unwrap())))
                        .collect::<Vec<_>>()
                        .join(",")
                ),
                Step::Remove(k) => format!("4,{}", text(k)),
            });
        }
        words.push("|".into());
        words.push(describe(run));
        words.push("|".into());
        let Moved {
            probes,
            copied,
            shifts,
            entering,
            changed,
            leaving,
        } = moved;
        words.push(format!(
            "{probes} {copied} {shifts} {entering} {changed} {leaving}"
        ));
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(std::env::var("OS_TRACE").unwrap())
            .unwrap();
        writeln!(f, "{}", words.join(" ")).unwrap();
        moved
    }
}
