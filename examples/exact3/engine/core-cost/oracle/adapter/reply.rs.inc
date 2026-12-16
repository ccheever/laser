pub fn reply(&mut self, suffix: &str, answer: Answer<'_>, again: bool) {
    let at = crate::k::cc_oldest(&self.rows, &self.labels, suffix.as_bytes()).unwrap();
    if at == u32::MAX {
        self.note(Self::line(13, suffix, "", "", "", 0));
        return;
    }
    let row = self.rows[at as usize];
    let (reply, tag, named, len) = match answer {
        Answer::Ok(body) => (
            Reply::Response {
                status: 200,
                headers: vec![],
                body: body.to_vec(),
            },
            14,
            String::new(),
            body.len(),
        ),
        Answer::Status(status) => (
            Reply::Response {
                status,
                headers: vec![],
                body: vec![],
            },
            15,
            format!("{answer:?}"),
            0,
        ),
        Answer::Failed(kind) => (
            Reply::Failed {
                kind,
                message: Self::line(17, "", "", "", "", 0).into(),
            },
            15,
            format!("{answer:?}"),
            0,
        ),
    };
    let verdict = self.e.deliver(&self.handles[row.slot as usize], reply);
    let label = std::str::from_utf8(&self.labels[row.start as usize..row.end as usize]).unwrap();
    let line = Self::line(tag, label, &named, &format!("{verdict:?}"), "", len as u64);
    let released = crate::k::cc_release(at, again, &mut self.rows, &mut self.labels).unwrap();
    if released != u64::MAX {
        self.handles.swap_remove(released as u32 as usize);
        self.rows.pop();
        self.labels.truncate((released >> 32) as usize);
    }
    self.note(line);
    self.settle()
}
