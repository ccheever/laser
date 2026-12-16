fn line(tag: u32, a: &str, b: &str, c: &str, d: &str, number: u64) -> String {
    let mut dst = vec![0; 64 + a.len() + b.len() + c.len() + d.len()];
    let len = crate::k::cc_note(
        tag,
        a.as_bytes(),
        b.as_bytes(),
        c.as_bytes(),
        d.as_bytes(),
        number,
        &mut dst,
    )
    .unwrap();
    assert_ne!(len, u32::MAX);
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()
}
fn note(&mut self, line: String) {
    if !line.is_empty() {
        self.run.lines.push(line)
    }
}
fn settle(&mut self) {
    let mut state = [crate::k::CCSettlement::default()];
    let mut ok = true;
    let mut r = None;
    loop {
        let step = crate::k::cc_settle(ok, &mut state).unwrap();
        match step {
            1 => {
                r = match self.e.take_revision() {
                    Ok(v) => v,
                    Err(why) => {
                        self.note(Self::line(0, &why.to_string(), "", "", "", 0));
                        None
                    }
                };
                ok = r.is_some();
            }
            2 => {
                if let Err(why) = self.scene.apply(r.as_ref().unwrap()) {
                    self.note(Self::line(1, &format!("{why:?}"), "", "", "", 0));
                    ok = false;
                }
            }
            3 => {
                let h = r.take().unwrap().header;
                let v =
                    self.e
                        .acknowledge(Acknowledgement::new(h.session, h.revision, h.generation));
                if v != Verdict::Accepted {
                    self.note(Self::line(2, &format!("{v:?}"), "", "", "", 0));
                }
            }
            4 => self.run.frames.push((self.scene.tables(), self.e.url())),
            5 => {
                for w in self.e.take_work() {
                    let start = self.labels.len();
                    self.labels
                        .resize(start + w.method.len() + 1 + w.url.len(), 0);
                    self.rows.push(Default::default());
                    let end = crate::k::cc_enqueue(
                        w.method.as_bytes(),
                        w.url.as_bytes(),
                        &mut self.rows,
                        &mut self.labels,
                    )
                    .unwrap();
                    assert_eq!(end as usize, self.labels.len());
                    self.handles.push(w.capability);
                    let label = std::str::from_utf8(&self.labels[start..]).unwrap();
                    self.note(Self::line(
                        3,
                        label,
                        &String::from_utf8_lossy(&w.body),
                        "",
                        "",
                        0,
                    ));
                }
            }
            6 => {
                let n = self.e.take_cancelled().len();
                self.note(Self::line(4, "", "", "", "", n as u64));
            }
            7 => self.note(Self::line(5, &self.e.url(), "", "", "", 0)),
            _ => break,
        }
    }
}
pub fn open(&mut self, url: &str) {
    let v = self.e.open(url);
    self.note(Self::line(6, url, &format!("{v:?}"), "", "", 0));
    self.settle()
}
fn node(&mut self, id: &str) -> Option<u32> {
    match self.e.sync(Question::Find { test_id: id.into() }) {
        Ok(Answered::Node(n)) => n,
        v => {
            self.note(Self::line(7, id, &format!("{v:?}"), "", "", 0));
            None
        }
    }
}
