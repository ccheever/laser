use super::{Item, Outcome};
use exact_diag::{Action, Diagnostic, Fix};
pub struct Data(pub Vec<u8>);
impl Data {
    fn end(&self) -> u32 {
        self.0.len().try_into().unwrap()
    }
    fn words(&mut self, nums: &[u32]) -> u32 {
        let start = self.end();
        for n in nums {
            self.0.extend(n.to_le_bytes())
        }
        start
    }
    fn bytes(&mut self, value: &[u8]) -> u32 {
        let start = self.words(&[value.len().try_into().unwrap()]);
        self.0.extend(value);
        start
    }
    fn text(&mut self, value: &str) -> u32 {
        self.bytes(value.as_bytes())
    }
    fn list(&mut self, values: &[u32]) -> u32 {
        let start = self.words(&[values.len().try_into().unwrap()]);
        self.words(values);
        start
    }
    fn fix(&mut self, fix: &Fix) -> u32 {
        let title = self.text(&fix.title);
        // Inline every field of the tagged action. No hashes, pointer
        // identities or host equality decisions cross the boundary.
        let mut raw = Self(vec![]);
        match &fix.action {
            Action::Command { argv } => {
                raw.words(&[1, argv.len().try_into().unwrap()]);
                for arg in argv {
                    raw.text(arg);
                }
            }
            Action::Edit { files } => {
                raw.words(&[0, files.len().try_into().unwrap()]);
                for file in files {
                    raw.text(&file.file);
                    raw.text(&file.revision);
                    raw.words(&[file.replacements.len().try_into().unwrap()]);
                    for r in &file.replacements {
                        raw.0.extend((r.start as u64).to_le_bytes());
                        raw.0.extend((r.end as u64).to_le_bytes());
                        raw.text(&r.text);
                    }
                }
            }
        }
        let action = self.bytes(&raw.0);
        self.words(&[title, fix.applicability as u32, action])
    }
    pub fn producer(&mut self, producer: &Option<Vec<String>>) {
        if let Some(argv) = producer {
            let mut raw = Self(vec![]);
            raw.words(&[argv.len().try_into().unwrap()]);
            for arg in argv {
                raw.text(arg);
            }
            let index = self.bytes(&raw.0);
            self.0[8..12].copy_from_slice(&index.to_le_bytes());
        }
    }
    pub fn items(items: &[Item], records: &[&Diagnostic]) -> Self {
        let mut d = Self(vec![0; 12]);
        let mut offsets = vec![];
        for item in items {
            let identity = d.bytes(item.file.identity.as_os_str().as_encoded_bytes());
            let written = d.text(&item.file.written);
            let tag = match item.outcome {
                Outcome::Applied(_) => 0,
                Outcome::WouldApply(_) => 1,
                Outcome::Skipped(_) => 2,
                Outcome::Failed(_) => 3,
            };
            let (id, detail, count, class, severity, title) = match &item.outcome {
                Outcome::Applied(w) | Outcome::WouldApply(w) => {
                    (0, d.text(&w.revision), w.bytes, 0, 0, 0)
                }
                Outcome::Skipped(r) | Outcome::Failed(r) => (
                    d.text(r.id.name),
                    d.text(&r.detail),
                    0,
                    r.id.class as u32,
                    r.id.severity as u32,
                    d.text(r.id.title),
                ),
            };
            let fix = d.text(&item.fix.title);
            let step = d.fix(item.fix);
            let revision = d.text(&item.edit.revision);
            offsets.push(d.words(&[
                identity,
                written,
                tag,
                id,
                detail,
                count as u32,
                (count >> 32) as u32,
                class,
                severity,
                title,
                item.record.try_into().unwrap(),
                fix,
                revision,
                step,
            ]));
        }
        let list = d.list(&offsets);
        d.0[..4].copy_from_slice(&list.to_le_bytes());
        let mut offsets = vec![];
        for record in records {
            let id = d.text(&record.id);
            let message = d.text(&record.message);
            let steps = record.fixes.iter().map(|f| d.fix(f)).collect::<Vec<_>>();
            let list = d.list(&steps);
            offsets.push(d.words(&[id, message, record.severity as u32, list]));
        }
        let list = d.list(&offsets);
        d.0[4..8].copy_from_slice(&list.to_le_bytes());
        d
    }
}
