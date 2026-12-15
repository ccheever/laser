// The scratch test modules call these two observation points. Their
// transport requests and assertions still run on the original Interim.
#[cfg(test)]
impl Interim {
    fn traced(&mut self, record: Record) -> Answer {
        self.traced_receipt(record).answer
    }
    fn traced_receipt(&mut self, record: Record) -> JournalReceipt {
        let t = tag(&record);
        let before = self.client.checkpoint();
        let n = self.journal.len();
        let secure = self.first_secure_type.map(|v| v as u64).unwrap_or(u64::MAX);
        let r = self.send_journaled(record);
        let ok = r.answer.result.is_ok();
        let verdict = r
            .answer
            .result
            .as_ref()
            .ok()
            .and_then(Answered::reply_verdict)
            .map(|v| v as u32)
            .unwrap_or(99);
        let opened = !matches!(&r.answer.result, Ok(Answered::Opened(Err(_))));
        let moved = self.client.checkpoint() != before;
        let d = match r.disposition {
            JournalDisposition::Keep => 0,
            JournalDisposition::Omit => 1,
            JournalDisposition::SecureType => 2,
        };
        println!(
            "TRACE {t} {n} {secure} {verdict} {moved} {opened} {ok} {d} {} {} {} {}",
            self.journal.len(),
            self.first_secure_type.map(|v| v as u64).unwrap_or(u64::MAX),
            r.answer.at.applied,
            r.answer.at.presented
        );
        r
    }
}
