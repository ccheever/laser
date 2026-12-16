// Only used to restore Rust's original receiver loop for the bypass test.
struct Decoded(mpsc::Receiver<Envelope>);
impl Decoded {
    fn try_recv(&self) -> Result<Job, mpsc::TryRecvError> {
        let e=self.0.try_recv()?;
        let v=f32::from_bits(e.row.value_bits);
        Ok(match e.row.kind {
            0=>Job::Pause,
            1=>Job::Resume,
            2=>Job::Rate((e.row.present!=0).then_some(v),e.reply.unwrap()),
            3=>Job::Latency(v,e.reply.unwrap()),
            4=>Job::Stop,
            _=>unreachable!(),
        })
    }
}
fn unpack(c: Scheduled) -> LinkConfig {
    LinkConfig {
        rate:(c.has_rate!=0).then(||f32::from_bits(c.rate_bits)),
        latency:(c.has_latency!=0).then(||f32::from_bits(c.latency_bits)),
        use_ca_link:c.ca_link!=0, paused:c.paused!=0,
    }
}
