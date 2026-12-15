// Rust results in the record layout envelopes.py documents, shared by
// envelope.rs and fuzz.rs. The including file supplies the imports.
const OPEN: u8 = 0;
const READERS: [fn(&[u8], Admission) -> Result<CollectionPlan, Error>; 4] = [
    CollectionPlan::decode_flat,
    CollectionPlan::decode,
    CollectionPlan::decode_served_extended,
    CollectionPlan::decode_extended,
];
const ADMISSIONS: [Admission; 3] = [Admission::Open, Admission::NoPort, Admission::InPlace];
const ERRORS: &str = "Truncated BadMagic DeriveOrder WrongEntry WrongSurface UnsupportedVersion \
FormatDigestMismatch UnadmittedTable TableDigestMismatch BadCount BadUtf8 TrailingBytes UnknownEnum \
BadReference BadCode UnknownValueTag NonFiniteValue ValueTooDeep RegionArms ArmOwner TimerWait \
ZeroInterval FrameTimer MutationSlotOwned MutationSlotType FaceWeight FaceStretch FaceSource \
DuplicateFace StackMembers StackMember GenericStacks TooManyStacks SiteTooDeep TypeCycle";
const REFUSALS: &str = "Count Name Authority Order Pitch Shape Key Region Action Statement \
Argument ResultSlot StatusSlot BodyGuard TooLarge NoPort ReplaceWhole SetFields AccountPolicy \
AccountSource AccountProjection AccountFetch Declaration Source";

fn put(out: &mut Vec<u8>, b: &[u8]) {
    out.extend((b.len() as u32).to_le_bytes());
    out.extend(b);
}

fn ordinal(list: &str, debug: &str) -> u32 {
    let name: String = debug.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
    1 + list.split_whitespace().position(|n| n == name).unwrap_or_else(|| panic!("{debug}")) as u32
}

fn plan_error(out: &mut Vec<u8>, e: &PlanError) {
    let (x, y) = match *e {
        PlanError::Truncated { needed, available } => (needed as u64, available as u64),
        PlanError::UnsupportedVersion(v) => (v as u64, 0),
        PlanError::FormatDigestMismatch { expected, actual } => (expected, actual),
        PlanError::BadCount(n) => (n as u64, 0),
        PlanError::TrailingBytes(n) => (n as u64, 0),
        _ => (0, 0),
    };
    out.extend(ordinal(ERRORS, &format!("{e:?}")).to_le_bytes());
    out.extend(x.to_le_bytes());
    out.extend(y.to_le_bytes());
}

fn error(out: &mut Vec<u8>, e: &Error) {
    match e {
        Error::Format(e) => {
            out.push(1);
            plan_error(out, e);
        }
        Error::Collection { name, reason } => {
            out.push(2);
            put(out, name.as_bytes());
            out.extend(ordinal(REFUSALS, &format!("{reason:?}")).to_le_bytes());
            match reason {
                Refusal::AccountFetch(source) => put(out, source.as_bytes()),
                _ => put(out, b""),
            }
            match reason {
                Refusal::Declaration(e) => plan_error(out, e),
                _ => out.extend([0u8; 20]),
            }
        }
        Error::ProductLinks { name } => {
            out.push(3);
            put(out, name.as_bytes());
        }
    }
}

fn settings(paging: &Paging) -> Vec<u8> {
    let mut w = Writer::default();
    match paging.body_cursor() {
        Some((pointer, query)) => {
            w.u8(1);
            w.string(pointer);
            w.string(query);
        }
        None => {
            w.u8(0);
            w.string("");
            w.string("");
        }
    }
    w.u16(paging.max_pages);
    w.into_vec()
}

fn raw_settings(kind: u8, pointer: &str, query: &str, cap: u16) -> Vec<u8> {
    let mut w = Writer::default();
    w.u8(kind);
    w.string(pointer);
    w.string(query);
    w.u16(cap);
    w.into_vec()
}

fn frame(digest: u64, blocks: [&[u8]; 2]) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(b"EXCL");
    w.u64(digest);
    for part in blocks {
        w.u32(part.len() as u32);
        w.bytes(part);
    }
    w.into_vec()
}

/// What an opened plan shows: its ordinary image, partition policy,
/// paging settings, each unit, and the cached classification.
fn opened(out: &mut Vec<u8>, plan: &CollectionPlan, policy: Option<AccountPartition>, paging: Option<&Paging>) {
    out.push(0);
    put(out, &plan.plan().encode());
    put(out, plan.declaration().name.as_bytes());
    out.push(match policy {
        Some(p) if p == AccountPartition::keep_sealed() => 0,
        Some(_) => 1,
        None => 255,
    });
    put(out, &paging.map(settings).unwrap_or_default());
    assert_eq!(plan.account_partition(), policy);
    assert_eq!(plan.paging(), paging);
    let mut units = vec![];
    plan.each_unit(&mut |c| units.push(c));
    out.extend((units.len() as u32).to_le_bytes());
    for c in units {
        out.extend(c.offset.to_le_bytes());
        out.extend(c.len.to_le_bytes());
    }
    out.push(u8::from(Units::needs_account_classification(plan)));
}

struct Out {
    bytes: Vec<u8>,
    count: usize,
}

impl Out {
    fn head(&mut self, name: &str, op: u8, reader: u8, admission: u8, input: &[u8], aux: &[u8]) {
        self.count += 1;
        put(&mut self.bytes, name.as_bytes());
        self.bytes.extend([op, reader, admission]);
        put(&mut self.bytes, input);
        put(&mut self.bytes, aux);
    }

    fn decode_account(&mut self, name: &str, input: &[u8], reader: u8, admission: u8) {
        let a = ADMISSIONS[admission as usize];
        let read = READERS[reader as usize];
        self.head(name, 1, reader, admission, input, b"");
        match CollectionPlan::decode_account(input, a, read) {
            Ok((plan, partition)) => opened(&mut self.bytes, &plan, Some(partition), None),
            Err(e) => error(&mut self.bytes, &e),
        }
        self.head(name, 2, reader, admission, input, b"");
        match CollectionPlan::decode_with_account(input, a, read) {
            Ok(plan) => {
                let policy = plan.account_partition();
                opened(&mut self.bytes, &plan, policy, None)
            }
            Err(e) => error(&mut self.bytes, &e),
        }
    }

    fn decode_paged(&mut self, name: &str, input: &[u8], reader: u8, admission: u8) {
        let a = ADMISSIONS[admission as usize];
        self.head(name, 4, 2, admission, input, b"");
        match CollectionPlan::decode_paged(input, a) {
            Ok((plan, paging)) => opened(&mut self.bytes, &plan, None, Some(&paging)),
            Err(e) => error(&mut self.bytes, &e),
        }
        self.head(name, 5, reader, admission, input, b"");
        match CollectionPlan::decode_with_paging(input, a, READERS[reader as usize]) {
            Ok(plan) => {
                let paging = plan.paging().cloned();
                opened(&mut self.bytes, &plan, None, paging.as_ref())
            }
            Err(e) => error(&mut self.bytes, &e),
        }
    }
}


fn paged(out: &mut Out, name: &str, plan: &CollectionPlan, served: &[u8], paging: &Paging) {
    let s = settings(paging);
    out.head(name, 6, 2, OPEN, served, &s);
    match CollectionPlan::from_plan_paged(plan.plan().clone(), plan.declaration().clone(), paging) {
        Ok((_, bytes)) => {
            out.bytes.push(0);
            put(&mut out.bytes, &bytes);
        }
        Err(e) => error(&mut out.bytes, &e),
    }
    out.decode_paged(name, &frame(SERVED_PAGED_DIGEST, [&s, served]), 1, OPEN);
}
