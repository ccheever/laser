fn resident_info(c: &CapabilityInfo) -> resident_k::SesCapability {
    use exact_engine_api::{Kind, Recovery};
    let kind = match c.kind {
        Kind::OneShot => 0,
        Kind::Subscription => 1,
        Kind::Durable(Recovery::Idempotent) => 2,
        Kind::Durable(Recovery::Unknown) => 3,
    };
    resident_k::SesCapability { session: c.session, generation: c.generation, owner: c.owner, kind, ticket: c.ticket }
}
