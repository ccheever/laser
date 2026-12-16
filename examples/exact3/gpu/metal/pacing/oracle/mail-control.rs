fn original_job(kind:u32,value:Option<f32>,reply:Option<mpsc::SyncSender<Result<(),String>>>) -> Envelope {
    Envelope {
        row:gm_pacing_jobs::GmLinkJob { kind, value_bits:value.map_or(0,f32::to_bits),
            present:value.is_some().into(), reply:reply.is_some().into() },
        reply,
    }
}
fn original_plan(c:LinkConfig) -> Scheduled {
    let latency=if c.use_ca_link {None} else {c.latency};
    Scheduled {rate_bits:c.rate.map_or(0,f32::to_bits),has_rate:c.rate.is_some().into(),
        latency_bits:latency.map_or(0,f32::to_bits),has_latency:latency.is_some().into(),
        ca_link:c.use_ca_link.into(),paused:c.paused.into()}
}
