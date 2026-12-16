// These are loans of generated rows. se_payload and se_header determine
// every offset and allocation request. The journal's slot is published last.
#[derive(Default)]
struct Replies {
    slots: Vec<k::SeStored>,
    fields: Vec<k::SeHeader>,
    bytes: Vec<u8>,
}
fn capability(c: &CapabilityInfo) -> k::SesCapability {
    use exact_engine_api::{Kind, Recovery};
    k::SesCapability {
        session: c.session,
        generation: c.generation,
        owner: c.owner,
        ticket: c.ticket,
        kind: match c.kind {
            Kind::OneShot => 0,
            Kind::Subscription => 1,
            Kind::Durable(Recovery::Idempotent) => 2,
            Kind::Durable(Recovery::Unknown) => 3,
        },
    }
}
fn extend_loan<T: Default>(v: &mut Vec<T>, size: u32) -> Done<()> {
    let n = size as usize;
    if n > v.len() {
        v.try_reserve(n - v.len()).map_err(|_| other())?;
        v.resize_with(n, T::default);
    }
    Ok(())
}
impl Replies {
    fn stage(
        &mut self,
        slot: u32,
        c: &CapabilityInfo,
        reply: &exact_engine_api::Reply,
    ) -> Done<()> {
        use exact_engine_api::Reply::*;
        let mut item = k::SeCompletion {
            key: capability(c),
            ..Default::default()
        };
        let (tag, detail, body): (u32, u32, &[u8]) = match reply {
            Response { status, body, .. } => (0, u32::from(*status), body),
            Failed { kind, message } => (1, *kind as u32, message.as_bytes()),
            Called(Ok(data)) => (2, 0, data),
            Called(Err(e)) => (3, e.kind as u32, e.message.as_bytes()),
            Durable(d) => {
                item.operation = d.operation;
                item.attempt = d.attempt;
                item.recovery = d.recovery as u32;
                match &d.outcome {
                    Ok(data) => (4, 0, data),
                    Err(e) => (5, e.kind as u32, e.message.as_bytes()),
                }
            }
        };
        item.tag = tag;
        item.detail = detail;
        loop {
            let need = k::se_payload(&mut self.slots, slot, &mut self.bytes, &item, body)
                .map_err(|_| other())?;
            if need == 0 {
                break;
            }
            if need == u64::MAX {
                return Err(other());
            }
            extend_loan(&mut self.slots, (need >> 32) as u32)?;
            extend_loan(&mut self.bytes, need as u32)?;
        }
        if let Response { headers, .. } = reply {
            for (name, value) in headers {
                loop {
                    let need = k::se_header(
                        &mut self.slots,
                        slot,
                        &mut self.fields,
                        &mut self.bytes,
                        name.as_bytes(),
                        value.as_bytes(),
                    )
                    .map_err(|_| other())?;
                    if need == 0 {
                        break;
                    }
                    if need == u64::MAX {
                        return Err(other());
                    }
                    extend_loan(&mut self.fields, (need >> 32) as u32)?;
                    extend_loan(&mut self.bytes, need as u32)?;
                }
            }
        }
        Ok(())
    }
    fn get(&self, slot: usize) -> Record {
        use exact_engine_api::{
            CallFailure, CallFailureKind as C, DurableCompletion, DurableFailure,
            DurableFailureKind as D, FailureKind as F, Kind, Recovery::*, Reply,
        };
        let row = self.slots[slot];
        let m = row.item;
        let c = m.key;
        let capability = CapabilityInfo {
            session: c.session,
            ticket: c.ticket,
            generation: c.generation,
            owner: c.owner,
            kind: [
                Kind::OneShot,
                Kind::Subscription,
                Kind::Durable(Idempotent),
                Kind::Durable(Unknown),
            ][c.kind as usize],
        };
        let span = |s: k::SesSpan| s.first as usize..s.first as usize + s.count as usize;
        let text = |s| String::from_utf8(self.bytes[span(s)].to_vec()).unwrap();
        let data = || self.bytes[span(row.body)].to_vec();
        let i = m.detail as usize;
        let reply = match m.tag {
            0 => Reply::Response {
                status: m.detail as u16,
                headers: self.fields[span(row.headers)]
                    .iter()
                    .map(|h| (text(h.name), text(h.value)))
                    .collect(),
                body: data(),
            },
            1 => Reply::Failed {
                kind: [F::Network, F::Timeout, F::Refused, F::Status, F::Decode][i],
                message: text(row.body),
            },
            2 => Reply::Called(Ok(data())),
            3 => Reply::Called(Err(CallFailure {
                kind: [C::UnknownSource, C::BadArguments, C::Unavailable][i],
                message: text(row.body),
            })),
            4 | 5 => Reply::Durable(DurableCompletion {
                operation: m.operation,
                attempt: m.attempt,
                recovery: [Idempotent, Unknown][m.recovery as usize],
                outcome: if m.tag == 4 {
                    Ok(data())
                } else {
                    Err(DurableFailure {
                        kind: [D::Unavailable, D::Refused, D::Aborted, D::RecoveryRequired][i],
                        message: text(row.body),
                    })
                },
            }),
            _ => unreachable!(),
        };
        Record::Reply { capability, reply }
    }
}
