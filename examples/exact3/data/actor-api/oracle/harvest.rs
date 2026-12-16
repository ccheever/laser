// Shadow only the door name in the input copy. Every decision comes from
// the original crate, including callback invocations and resume progress.
use exact_data_actor_api as rust;
use std::cell::Cell;
use std::ops::{Deref, DerefMut};
struct ActorDoor(rust::ActorDoor);
impl Deref for ActorDoor {
    type Target = rust::ActorDoor;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for ActorDoor {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
fn bytes(b: &[u8]) -> String {
    b.iter().map(|x| format!("\\x{x:02x}")).collect()
}
fn status<T>(r: &Result<T, ActorError>) -> u32 {
    use ActorError::*;
    match r {
        Ok(_) => 0,
        Err(e) => match e {
            VersionDisagreement { .. } => 11,
            RetiredCarrier { .. } => 12,
            UnknownGrant { .. } => 13,
            DuplicateStream { .. } => 14,
            WrongPartition { .. } => 15,
            StaleCarrierGeneration { .. } => 16,
            StaleAccountEpoch { .. } => 17,
            WrongShape { .. } => 18,
            SequenceGap { .. } => 19,
            CreditExhausted { .. } => 20,
            BudgetExceeded { field, .. } => match *field {
                "max_text" => 23,
                "max_bytes" => 24,
                _ => 25,
            },
            InvalidTransition(s) => match *s {
                "retired owner cannot revive" => 30,
                "use resume_stream to deliver queued frames in order" => 31,
                "reissue_grant stream_id must match existing stream" => 32,
                "cannot reissue grant while queued frames remain unresumed" => 33,
                "reissued grant must carry fresh grant_id and correlation" => 34,
                "resume_stream target must be Active or HiddenKept" => 35,
                "queued frames must be resumed before active delivery" => 36,
                other => panic!("{other}"),
            },
            InvalidPayload(_) => 50,
            _ => panic!("{e:?}"),
        },
    }
}

fn context<T>(r: &Result<T, ActorError>) {
    use ActorError::*;
    if let Err(err) = r {
        match err {
            UnknownGrant{grant_id}=>println!("\tif q[16]!={grant_id}: return false"),
            StaleAccountEpoch{expected,got}=>println!("\tif q[2]!={expected} or q[10]!={got}: return false"),
            StaleCarrierGeneration{expected,got}=>println!("\tif q[3]!={expected} or q[11]!={got}: return false"),
            WrongShape{expected,got}=>println!("\tif q[16]!={expected} or q[12]!={got}: return false"),
            SequenceGap{expected,got}=>println!("\tif q[16]!={expected} or q[13]!={got}: return false"),
            CreditExhausted{requested_bytes,remaining_items,remaining_bytes}=>println!("\tif q[16]!={requested_bytes} or q[17]!={remaining_items} or q[18]!={remaining_bytes}: return false"),
            InvalidTransition(text)=>println!("\tif not actor_message_ok(code: {}, expected: b\"{}\"): return false",status(r),bytes(text.as_bytes())),
            BudgetExceeded{field:"max_ordering_cursors",value,limit}=>println!("\tif q[16]!={value} or q[7]!={limit}: return false"),
            _=>{}
        }
    }
}
impl ActorDoor {
    fn new(s: &str, ep: u64, g: u64, b: DecodeBudget) -> Self {
        let a = Self(rust::ActorDoor::new(s, ep, g, b));
        a.start(0, 0);
        a.check(0, "", &[]);
        a
    }
    fn start(&self, op: u32, id: u64) {
        println!("\tq[0]={op}\n\tq[1]={id}\n\tq[2]={}\n\tq[3]={}\n\tq[4]={}\n\tq[5]={}\n\tq[6]={}\n\tq[7]={}\n\tq[15]=0",self.account_partition_epoch,self.carrier_generation,self.retired as u8,self.budget.max_text,self.budget.max_bytes,self.max_ordering_cursors);
    }
    fn check(&self, code: u32, k: &str, p: &[u8]) {
        println!("\tif actor_door(edit m: m.as_mut_slice(), edit q: q.as_mut_slice(), account: b\"acct-1\", key: b\"{}\", payload: b\"{}\")!={code}: return false",bytes(k.as_bytes()),bytes(p));
    }
    fn snapshot(&self, id: u64) {
        if let Some(n) = self.committed_count(id) {
            let (a, b) = self.remaining_credits(id).unwrap();
            println!("\tq[0]=11\n\tq[1]={id}");
            self.check(0, "", &[]);
            println!("\tif q[16]!={n} or q[17]!={} or q[18]!={} or q[19]!={a} or q[20]!={b}: return false",self.queued_count(id).unwrap(),self.last_seq(id).unwrap());
        }
    }
    fn register_stream(
        &mut self,
        g: PassthroughGrant,
        a: usize,
        b: usize,
    ) -> Result<(), ActorError> {
        self.grant(1, g.stream_id, g, a, b)
    }
    fn reissue_grant(
        &mut self,
        id: u64,
        g: PassthroughGrant,
        a: usize,
        b: usize,
    ) -> Result<(), ActorError> {
        self.grant(4, id, g, a, b)
    }
    fn grant(
        &mut self,
        op: u32,
        id: u64,
        g: PassthroughGrant,
        a: usize,
        b: usize,
    ) -> Result<(), ActorError> {
        let r = if op == 1 {
            self.0.register_stream(g.clone(), a, b)
        } else {
            self.0.reissue_grant(id, g.clone(), a, b)
        };
        if op == 1
            && a == 8
            && b == 4096
            && self.max_ordering_cursors == 4096
            && self.account_partition_epoch == 1
            && id <= 1000
        {
            assert!(r.is_ok());
            if id == 1 {
                println!("\tif not actor_many(edit m: m.as_mut_slice(), edit q: q.as_mut_slice(), count: ACTOR_N): return false");
            }
            return r;
        }
        self.start(op, id);
        println!("\tq[8]={}\n\tq[9]={}\n\tq[10]={}\n\tq[11]={}\n\tq[12]={}\n\tq[13]={a}\n\tq[14]={b}\n\tq[19]={}",g.grant_id,g.correlation,g.account_partition_epoch,g.carrier_generation,g.permitted_shape_id,g.stream_id);
        self.check(status(&r), &g.account_partition_id, &[]);
        context(&r);
        self.snapshot(id);
        r
    }
    fn grant_credit(&mut self, id: u64, a: usize, b: usize) -> Result<(), ActorError> {
        self.start(2, id);
        println!("\tq[13]={a}\n\tq[14]={b}");
        let r = self.0.grant_credit(id, a, b);
        self.check(status(&r), "", &[]);
        context(&r);
        self.snapshot(id);
        r
    }
    fn set_owner_life(&mut self, id: u64, l: OwnerLife) -> Result<(), ActorError> {
        self.start(3, id);
        println!("\tq[13]={}", l as u8);
        let r = self.0.set_owner_life(id, l);
        self.check(status(&r), "", &[]);
        context(&r);
        self.snapshot(id);
        r
    }
    fn resume_stream(
        &mut self,
        id: u64,
        l: OwnerLife,
        mut f: impl FnMut(&StreamDelta) -> Result<(), ActorError>,
    ) -> Result<ResumeOutcome, ActorError> {
        self.start(5, id);
        println!("\tq[13]={}", l as u8);
        let mut frames = vec![];
        let r = self.0.resume_stream(id, l, |d| {
            let result = f(d);
            frames.push((d.clone(), result.is_ok()));
            result
        });
        for (d, ok) in frames {
            self.check(42, "", &[]);
            println!(
                "\tif q[17]!={} or q[19]!={} or q[21]!={}: return false",
                d.seq,
                d.ordering_key.len(),
                d.payload.len()
            );
            for (j, &x) in d.ordering_key.as_bytes().iter().enumerate() {
                println!("\tif m[as_u32(q[18])+{j}]!={x}: return false")
            }
            for (j, &x) in d.payload.iter().enumerate() {
                println!("\tif m[as_u32(q[20])+{j}]!={x}: return false")
            }
            println!("\tq[15]={}", if ok { 1 } else { 2 });
        }
        self.check(status(&r), "", &[]);
        if let Ok(res) = &r {
            println!("\tif q[16]!={}: return false", res.remaining);
        }
        context(&r);
        self.snapshot(id);
        r
    }
    fn admit_delta(
        &mut self,
        d: StreamDelta,
        v: impl FnOnce(&[u8], &DecodeBudget) -> Result<(), ActorError>,
        f: impl FnOnce(&StreamDelta) -> Result<(), ActorError>,
    ) -> Result<DeliveryVerdict, ActorError> {
        let step = Cell::new(0);
        let r = self.0.admit_delta(
            d.clone(),
            |p, b| {
                step.set(1);
                v(p, b)?;
                step.set(2);
                Ok(())
            },
            |frame| {
                step.set(3);
                f(frame)?;
                step.set(4);
                Ok(())
            },
        );
        self.start(6, d.stream_id);
        println!(
            "\tq[8]={}\n\tq[9]={}\n\tq[10]={}\n\tq[11]={}\n\tq[12]={}\n\tq[13]={}",
            d.grant_id, d.correlation, d.account_partition_epoch, d.version, d.shape_id, d.seq
        );
        let call = |c| self.check(c, &d.ordering_key, &d.payload);
        if step.get() > 0 {
            call(40);
            println!("\tq[15]=1");
        }
        if step.get() > 2 {
            call(41);
            println!("\tq[15]=2");
        }
        use DeliveryVerdict::*;
        if step.get() % 2 == 0 {
            call(match r {
                Ok(Accepted { .. }) => 1,
                Ok(DuplicateDropped) => 2,
                Ok(HeldPaused) => 3,
                Ok(DroppedOwnerEnded) => 4,
                Err(_) => status(&r),
            });
            if let Ok(Accepted { lookups }) = r {
                println!("\tif q[16]!={lookups}: return false")
            }
        }
        if step.get() % 2 == 0 {
            context(&r);
        }
        self.snapshot(d.stream_id);
        r
    }
    fn sign_out(&mut self) -> u64 {
        self.start(7, 0);
        let n = self.0.sign_out();
        self.check(0, "", &[]);
        println!("\tif q[2]!={n}: return false");
        n
    }
    fn finish_open_handle(&mut self, id: u64) -> bool {
        self.start(9, id);
        let b = self.0.finish_open_handle(id);
        self.check(if b { 0 } else { 12 }, "", &[]);
        b
    }
    fn retire_carrier(&mut self) -> Vec<u64> {
        self.start(8, 0);
        let v = self.0.retire_carrier();
        self.check(0, "", &[]);
        println!("\tif q[4]!=1 or q[17]!={}: return false", v.len());
        for h in &v {
            println!("\tif m[as_u32(q[16])+1]!={h}: return false\n\tq[16]=m[as_u32(q[16])]");
        }
        v
    }
}
fn extras() {
    let mut d = ActorDoor::new("acct-1", 1, 7, DecodeBudget::default());
    d.max_ordering_cursors = 1;
    d.register_stream(sample_grant(1, 1), usize::MAX, usize::MAX)
        .unwrap();
    d.grant_credit(1, 2, 1).unwrap();
    let mut seed = 2123u64;
    for _ in 0..2 {
        let _ = d.admit_delta(
            sample_delta(1, 1, 1, b"x"),
            accept_nonempty_utf8,
            |_| Ok(()),
        );
    }
    for n in 0..12 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut f = sample_delta(1, if n == 0 { 1 } else { seed % 6 }, 1, b"x");
        if n == 3 {
            f.shape_id = 9
        }
        if n == 4 {
            f.seq = 2;
            f.ordering_key = "room-b".into()
        }
        let _ = d.admit_delta(f, accept_nonempty_utf8, |_| Ok(()));
    }
    let _ = d.resume_stream(1, OwnerLife::HiddenPaused, |_| Ok(()));
    d.budget.max_text = 1;
    let _ = d.admit_delta(
        sample_delta(1, 1, 1, b"x"),
        accept_nonempty_utf8,
        |_| Ok(()),
    );
    d.budget.max_text = 9;
    d.budget.max_bytes = 0;
    let _ = d.admit_delta(
        sample_delta(1, 1, 1, b"x"),
        accept_nonempty_utf8,
        |_| Ok(()),
    );
}
include!(env!("ACTOR_INPUTS"));
pub fn predicates() {
    use std::collections::BTreeMap;
    let d = rust::ActorDoor::new("p1", 1, 1, DecodeBudget::default());
    let p = ActorResponsePredicate {
        name: "actor-id-match".into(),
        request_field: "id".into(),
        reply_field: "id".into(),
        admission: true,
    };
    let table = |value: &str| BTreeMap::from([("id".into(), value.to_owned())]);
    let wire = |s: &str| {
        bytes(&[
            2,
            0,
            0,
            0,
            b'i',
            b'd',
            2,
            0,
            0,
            0,
            s.as_bytes()[0],
            s.as_bytes()[1],
        ])
    };
    println!("pub fn test_actor_predicates() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8, 192]=fixed_new()");
    for v in ["42", "99", ""] {
        let reply = if v.is_empty() {
            BTreeMap::new()
        } else {
            table(v)
        };
        if let Err(ActorError::ProtocolViolation { reason, .. }) =
            d.check_reply_admission(std::slice::from_ref(&p), &table("42"), &reply)
        {
            let lhs = bytes(format!("{:?}", table("42").get("id")).as_bytes());
            let rhs = bytes(format!("{:?}", reply.get("id")).as_bytes());
            println!("\tif actor_reason(edit dst: dst.as_mut_slice(), name: b\"actor-id-match\", request: b\"id\", lhs: b\"{lhs}\", reply: b\"id\", rhs: b\"{rhs}\")!={}: return false",reason.len());
            for (i, b) in reason.bytes().enumerate() {
                println!("\tif dst[{i}]!={b}: return false");
            }
        }
        let code = d
            .check_reply_admission(std::slice::from_ref(&p), &table("42"), &reply)
            .is_err() as u8;
        println!("\tif actor_predicate(fields: b\"\\x01\\x02\\x00\\x00\\x00id\\x02\\x00\\x00\\x00id\", request: b\"{}\", reply: b\"{}\")!={code}: return false",wire("42"),if v.is_empty(){String::new()}else{wire(v)});
    }
    println!("\treturn true");
}

fn edges() {
    let mut d = ActorDoor::new("acct-1", 1, 7, DecodeBudget::default());
    let mut g = sample_grant(1, 1);
    g.account_partition_id = "acct-2".into();
    let _ = d.register_stream(g, 1, 7);
    let mut g = sample_grant(1, 1);
    g.carrier_generation = 8;
    let _ = d.register_stream(g, 1, 7);
    let _ = d.register_stream(sample_grant(1, 2), 1, 7);
    let _ = d.grant_credit(17, 1, 5);
    let _ = d.set_owner_life(19, OwnerLife::Active);
    let _ = d.resume_stream(13, OwnerLife::Active, |_| Ok(()));
    let _ = d.reissue_grant(1, sample_grant(2, 1), 1, 7);
    let _ = d.reissue_grant(1, sample_grant(1, 1), 1, 7);
    let _ = d.admit_delta(sample_delta(99, 1, 1, b"a"), accept_nonempty_utf8, |_| {
        Ok(())
    });
    d.register_stream(sample_grant(1, 1), 1, 7).unwrap();
    let mut delta = sample_delta(1, 1, 1, b"a");
    delta.correlation += 1;
    let _ = d.admit_delta(delta, accept_nonempty_utf8, |_| Ok(()));
    for (n, payload) in [(0, &b"a"[..]), (2, b"a"), (1, b"ab"), (1, b"a"), (2, b"a")] {
        let _ = d.admit_delta(sample_delta(1, n, 1, payload), accept_nonempty_utf8, |_| {
            Ok(())
        });
    }
    d.sign_out();
    let _ = d.grant_credit(1, 1, 7);
    let _ = d.set_owner_life(1, OwnerLife::HiddenKept);
    let _ = d.resume_stream(1, OwnerLife::Active, |_| Ok(()));
    d.retire_carrier();
    let _ = d.register_stream(sample_grant(4, 2), 1, 7);
    let _ = d.grant_credit(1, 0, 0);
    let _ = d.set_owner_life(1, OwnerLife::Active);
    let _ = d.resume_stream(1, OwnerLife::Active, |_| Ok(()));
    let _ = d.reissue_grant(1, sample_grant(1, 2), 1, 7);
    d.retire_carrier();
}
// Paths the audit's wider mutation sample found untested: table growth
// followed by lookups of every stream, an account identity that is a prefix
// or an extension of the door's, equal-length cursor keys, an unknown stream
// whose envelope equals the region header words, cursor reuse under a cap of
// one, and a fenced sign-out with open handles before retirement.
fn audit_paths() {
    let mut d = ActorDoor::new("acct-1", 1, 7, DecodeBudget::default());
    for id in 1..=6 {
        d.register_stream(sample_grant(id, 1), 9, 900).unwrap();
    }
    for id in 1..=6 {
        d.snapshot(id);
    }
    for partition in ["acct", "acct-12", "acct-2"] {
        let mut g = sample_grant(7, 1);
        g.account_partition_id = partition.into();
        let _ = d.register_stream(g, 1, 7);
    }
    // Equal-length keys, then keys that are prefixes of a stored key and
    // the reverse: a cursor is found only by its whole key.
    for (seq, key) in [(1, "ka"), (2, "kb"), (3, "ka"), (4, "kb"), (5, "kab"), (6, "k"), (2, "k"), (7, "ka"), (8, "kab")] {
        let mut f = sample_delta(1, seq, 1, b"x");
        f.ordering_key = key.into();
        let _ = d.admit_delta(f, accept_nonempty_utf8, |_| Ok(()));
    }
    // Stream 1's grant is 201 with correlation 101: one field wrong at a time.
    for (grant, correlation, epoch) in [(202, 101, 1), (201, 102, 1), (201, 101, 2), (201, 101, 1)] {
        let mut f = sample_delta(1, 20, epoch, b"x");
        f.grant_id = grant;
        f.correlation = correlation;
        let _ = d.admit_delta(f, accept_nonempty_utf8, |_| Ok(()));
    }
    let mut f = sample_delta(99, 1, 1, b"x");
    f.grant_id = 16;
    f.correlation = 8;
    let _ = d.admit_delta(f, accept_nonempty_utf8, |_| Ok(()));
    let mut d = ActorDoor::new("acct-1", 1, 7, DecodeBudget::default());
    d.max_ordering_cursors = 1;
    d.register_stream(sample_grant(1, 1), 9, 900).unwrap();
    // With one cursor allowed, a new key is refused (25) and leaves the
    // sequence at 3, so each later key is tried at sequence 4.
    for (seq, key) in [(1, "ka"), (2, "ka"), (3, "ka"), (4, "kb"), (4, "k"), (4, "kab"), (4, "ka")] {
        let mut f = sample_delta(1, seq, 1, b"x");
        f.ordering_key = key.into();
        let _ = d.admit_delta(f, accept_nonempty_utf8, |_| Ok(()));
    }
    let mut d = ActorDoor::new("acct-1", u64::MAX, 7, DecodeBudget::default());
    d.finish_open_handle(5);
    d.finish_open_handle(6);
    d.register_stream(sample_grant(1, u64::MAX), 9, 900).unwrap();
    d.sign_out();
    d.retire_carrier();
}
// Life changes on streams that hold frames or have a stale epoch, a
// retired owner retired again, and a reissue across a sign-out.
fn door_edges() {
    let mut d = ActorDoor::new("acct-1", 1, 7, DecodeBudget::default());
    d.register_stream(sample_grant(1, 1), 9, 900).unwrap();
    d.register_stream(sample_grant(2, 1), 9, 900).unwrap();
    let _ = d.set_owner_life(1, OwnerLife::HiddenPaused);
    let _ = d.admit_delta(sample_delta(1, 1, 1, b"x"), accept_nonempty_utf8, |_| Ok(()));
    let _ = d.set_owner_life(1, OwnerLife::HiddenPaused);
    let _ = d.set_owner_life(1, OwnerLife::Active);
    let _ = d.set_owner_life(2, OwnerLife::Retired);
    let _ = d.set_owner_life(2, OwnerLife::Retired);
    let _ = d.grant_credit(2, 1, 1);
    d.sign_out();
    let _ = d.set_owner_life(1, OwnerLife::HiddenPaused);
    let _ = d.grant_credit(1, 1, 1);
    let mut g = sample_grant(1, 2);
    g.grant_id += 10;
    g.correlation += 10;
    let _ = d.set_owner_life(1, OwnerLife::Inactive);
    let _ = d.reissue_grant(1, g, 1, 8);
    let _ = d.admit_delta(sample_delta(1, 2, 2, b"x"), accept_nonempty_utf8, |_| Ok(()));
    let mut f = sample_delta(1, 2, 2, b"x");
    f.grant_id = 211;
    f.correlation = 111;
    let _ = d.admit_delta(f, accept_nonempty_utf8, |_| Ok(()));
}
fn reissue_history() {
    let mut d = ActorDoor::new("acct-1", 1, 7, DecodeBudget::default());
    d.register_stream(sample_grant(1, 1), 2, 40).unwrap();
    d.set_owner_life(1, OwnerLife::HiddenPaused).unwrap();
    d.admit_delta(sample_delta(1, 1, 1, b"hold"), accept_nonempty_utf8, |_| {
        Ok(())
    })
    .unwrap();
    let mut g = sample_grant(1, 1);
    g.grant_id += 1;
    g.correlation += 1;
    let _ = d.reissue_grant(1, g.clone(), 1, 8);
    let _ = d.set_owner_life(1, OwnerLife::HiddenKept);
    d.set_owner_life(1, OwnerLife::Inactive).unwrap();
    d.reissue_grant(1, g.clone(), 1, 8).unwrap();
    g.grant_id -= 1;
    g.correlation += 1;
    let _ = d.reissue_grant(1, g.clone(), 1, 8);
    g.grant_id += 2;
    g.correlation -= 2;
    let _ = d.reissue_grant(1, g.clone(), 1, 8);
    d.set_owner_life(1, OwnerLife::Retired).unwrap();
    let _ = d.set_owner_life(1, OwnerLife::Active);
    let _ = d.resume_stream(1, OwnerLife::Active, |_| Ok(()));
    let _ = d.reissue_grant(1, g, 1, 8);
}
pub fn diagnostics() {
    println!("pub fn test_actor_errors() -> bool:\n\tfacets no_gc, fuel\n\tvar w: FixedArray[u64, 3]=fixed_new()");
    for (field, value, limit) in [("max_text", 100, 99), ("π", usize::MAX, 0), ("", 0, 1)] {
        let err = ActorError::from(BudgetError {
            field,
            value,
            limit,
        });
        let ActorError::BudgetExceeded {
            field: f,
            value: v,
            limit: l,
        } = err
        else {
            panic!("unexpected error")
        };
        println!("\tif actor_budget_error(edit dst: w.as_mut_slice(), field: b\"{}\", value: {value}, limit: {limit})!=0: return false\n\tif w[0]!={} or w[1]!={v} or w[2]!={l}: return false",bytes(field.as_bytes()),f.len());
    }
    let src = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"));
    let mut messages = vec![];
    for tail in src.split("ActorError::InvalidTransition(").skip(1) {
        let text = tail.split('"').nth(1).unwrap();
        if !messages.contains(&text) {
            messages.push(text)
        }
    }
    assert_eq!(messages.len(), 18);
    for (index, text) in messages.into_iter().enumerate() {
        let code = if index < 11 { index + 1 } else { index + 19 };
        println!(
            "\tif not actor_message_ok(code: {code}, expected: b\"{}\"): return false",
            bytes(text.as_bytes())
        );
    }
    println!("\treturn true");
}

pub fn ordered_predicates() {
    use std::collections::BTreeMap;
    let door = rust::ActorDoor::new("acct-1", 1, 7, DecodeBudget::default());
    fn string(v: &mut Vec<u8>, s: &str) {
        v.extend(u32::try_from(s.len()).expect("actor field length").to_le_bytes());
        v.extend(s.as_bytes());
    }
    fn table(map: &BTreeMap<String, String>) -> Vec<u8> {
        let mut out = vec![];
        for (k, v) in map {
            string(&mut out, k);
            string(&mut out, v)
        }
        out
    }
    let rules: Vec<_> = [
        (false, "skip", "unused"),
        (true, "a", "b"),
        (true, "π", "copy"),
        (true, "", ""),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (admission, key, reply))| ActorResponsePredicate {
        name: i.to_string(),
        admission,
        request_field: key.into(),
        reply_field: reply.into(),
    })
    .collect();
    println!("pub fn test_actor_ordered_predicates() -> bool:\n\tfacets no_gc, fuel");
    for (x, y) in [
        (None, None),
        (Some(""), None),
        (None, Some("")),
        (Some(""), Some("")),
        (Some("a"), Some("ab")),
        (Some("π"), Some("π")),
        (Some("xy"), Some("xz")),
    ] {
        let mut a = BTreeMap::from([("a".to_string(), "42".to_string()), ("".into(), "q".into())]);
        let mut b = BTreeMap::from([("b".to_string(), "42".to_string()), ("".into(), "q".into())]);
        if let Some(v) = x {
            a.insert("π".into(), v.into());
        }
        if let Some(v) = y {
            b.insert("copy".into(), v.into());
        }
        for n in [0, 1, 4] {
            let mut buf = vec![];
            for item in &rules[..n] {
                buf.push(item.admission as u8);
                string(&mut buf, &item.request_field);
                string(&mut buf, &item.reply_field);
            }
            let answer = match door.check_reply_admission(&rules[..n], &a, &b) {
                Ok(()) => 0,
                Err(ActorError::ProtocolViolation { predicate, .. }) => {
                    predicate.parse::<usize>().unwrap() + 1
                }
                other => panic!("{other:?}"),
            };
            println!("\tif actor_predicate(fields: b\"{}\", request: b\"{}\", reply: b\"{}\")!={answer}: return false",bytes(&buf),bytes(&table(&a)),bytes(&table(&b)));
        }
    }
    println!("\treturn true");
}
