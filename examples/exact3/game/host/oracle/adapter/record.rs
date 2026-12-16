use super::{Refusal, MAX_RECORD_BYTES};
use laser_host_binding::ffi as k;
pub struct BoundedText {
    stage: k::GhBoundedText,
    bytes: Box<[u8]>,
}
impl Default for BoundedText {
    fn default() -> Self {
        Self {
            stage: k::gh_stage().unwrap(),
            bytes: vec![0; MAX_RECORD_BYTES].into_boxed_slice(),
        }
    }
}
impl std::fmt::Write for BoundedText {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        // Preserve the first excess byte so K still latches the refusal.
        let bytes = &s.as_bytes()[..s.len().min(MAX_RECORD_BYTES + 1)];
        let ok = if MAX_RECORD_BYTES == crate::MAX_RECORD_BYTES {
            k::gh_write_str(&mut self.stage, &mut self.bytes, bytes)
        } else {
            k::gh_write_bounded(
                &mut self.stage,
                &mut self.bytes,
                bytes,
                MAX_RECORD_BYTES as u64,
            )
        }
        .unwrap();
        ok.then_some(()).ok_or(std::fmt::Error)
    }
}
pub struct Record<S> {
    state: k::GhRecord,
    foreign: Option<S>,
}
impl<S> Default for Record<S> {
    fn default() -> Self {
        Self {
            state: k::gh_record().unwrap(),
            foreign: None,
        }
    }
}
impl<S: PartialEq> Record<S> {
    pub fn whole(&mut self) {
        k::gh_whole(&mut self.state).unwrap();
        // K invalidates the identity. Drop the corresponding object now,
        // as required by the original lifetime of S.
        if !self.state.has_fields {
            self.foreign = None;
        }
    }
    pub fn write(
        &mut self,
        fields: S,
        publication: &str,
        out: &mut String,
        json: impl FnOnce(&mut BoundedText) -> std::fmt::Result,
    ) -> Result<Option<u64>, Refusal> {
        let equal = self
            .foreign
            .as_ref()
            .is_some_and(|previous| previous == &fields);
        let plan = k::gh_write_plan(&self.state, equal).unwrap();
        if !plan.write {
            return Ok(None);
        }
        let mut w = BoundedText::default();
        let ok = json(&mut w).is_ok();
        let mut dest = vec![0; w.stage.capacity as usize];
        let code = k::gh_write(
            &mut self.state,
            plan.key,
            // K checks UTF-8. The entire name is already a Rust str.
            crate::first_span(publication).as_bytes(),
            w.stage,
            &w.bytes,
            ok,
            &mut dest,
        )
        .unwrap();
        if code != 0 {
            return Err(crate::refusal(8 + code, publication));
        }
        dest.truncate(self.state.length as _);
        self.foreign = Some(fields);
        *out = String::from_utf8(dest).unwrap();
        Ok(Some(self.state.sequence))
    }
}
