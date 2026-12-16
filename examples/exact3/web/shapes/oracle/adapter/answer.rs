// Only the test adapter wraps the result. Moving or dropping a reply does
// not count as reading it. The first read records the originating call.
pub struct Answer {
    op: u32,
    owner: &'static str,
    text: String,
    read: std::cell::Cell<bool>,
}

impl Answer {
    fn consumed(&self) {
        if !self.read.replace(true) {
            trace(self.op, self.owner, 128);
        }
    }

    pub fn into_string(self) -> String {
        self.consumed();
        self.text
    }
}

impl std::ops::Deref for Answer {
    type Target = str;
    fn deref(&self) -> &str {
        self.consumed();
        &self.text
    }
}

impl PartialEq<&str> for Answer {
    fn eq(&self, other: &&str) -> bool {
        &**self == *other
    }
}

#[track_caller]
pub fn observed_emit(op: u32, args: &[u32], fields: &[&str]) -> Answer {
    let owner = std::panic::Location::caller().file();
    let text = emit(op, args, fields);
    Answer {
        op,
        owner,
        text,
        read: std::cell::Cell::new(false),
    }
}
