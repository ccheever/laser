// Rust holds only the live mpsc endpoint beside the K message.
struct Envelope {
    row: gm_pacing_jobs::GmLinkJob,
    reply: Option<mpsc::SyncSender<Result<(), String>>>,
}
fn wire(job: Job) -> Envelope {
    let (kind, value, reply) = match job {
        Job::Pause => (0, None, None),
        Job::Resume => (1, None, None),
        Job::Rate(rate, reply) => (2, rate, Some(reply)),
        Job::Latency(latency, reply) => (3, Some(latency), Some(reply)),
        Job::Stop => (4, None, None),
    };
    let mut row = gm_pacing_jobs::GmLinkJob::default();
    let status = gm_pacing_jobs::gm_link_post(
        &mut row, kind, value.is_some(), value.map_or(0, f32::to_bits), reply.is_some(),
    ).unwrap();
    assert_eq!(status, 0);
    Envelope { row, reply }
}

type Scheduled = gm_pacing_jobs::GmLinkConfig;
fn plan(config: LinkConfig) -> Scheduled {
    let mut row = Scheduled::default();
    let status = gm_pacing_jobs::gm_link_plan(
        &mut row, config.rate.is_some(), config.rate.map_or(0, f32::to_bits),
        config.latency.is_some(), config.latency.map_or(0, f32::to_bits),
        config.use_ca_link, config.paused,
    ).unwrap();
    assert_eq!(status, row.ca_link);
    row
}
