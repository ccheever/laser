// Only the separate harvest run imports these observers. In particular
// they are absent from both runs of the unmodified allocation tests.
use super::*;
use exact_plan::{launch_set::LaunchRow, Plan};
use std::hash::{Hash, Hasher};
use std::io::Write;

pub fn record(event: impl std::fmt::Debug) {
    let dir = std::env::var("LOADER_TRACE").unwrap();
    let thread = std::thread::current();
    let name = thread.name().unwrap();
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::path::Path::new(&dir).join(name))
        .unwrap();
    writeln!(file, "{event:?}").unwrap();
}
fn payload(bytes: &[u8]) -> (usize, u64) {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut h);
    (bytes.len(), h.finish())
}
fn reply(r: &Reply) -> String {
    match r {
        Reply::Response {
            status,
            headers,
            body,
        } => format!("{:?}", (status, headers, payload(body))),
        _ => format!("{r:?}"),
    }
}
struct Tap<'a, T>(&'a mut T);
impl<T: Transport> Transport for Tap<'_, T> {
    fn start(&mut self, x: Exchange, r: &Request) {
        record(("start", x.info().ticket, r));
        self.0.start(x, r)
    }
    fn abort(&mut self, x: &Exchange) {
        record(("abort", x.info().ticket));
        self.0.abort(x)
    }
}
impl<C: Clone + std::fmt::Debug> Loader<C> {
    pub fn trace_pump<E: Engine<Capability = C>, T: Transport>(
        &mut self,
        e: &mut E,
        t: &mut T,
        now: Time,
    ) -> Vec<(Exchange, Verdict)> {
        let result = self.pump(e, &mut Tap(t), now);
        record((
            "pump",
            now,
            result
                .iter()
                .map(|(x, v)| (x.info().ticket, *v))
                .collect::<Vec<_>>(),
        ));
        result
    }
    pub fn trace_complete(&mut self, x: &Exchange, r: Reply, now: Time) -> Verdict {
        let input = reply(&r);
        let v = self.complete(x, r, now);
        record(("complete", x.info().ticket, now, input, v));
        v
    }
}
fn settled(now: Time, s: faults::Settled) -> faults::Settled {
    record((
        "settle",
        now,
        s.completed
            .iter()
            .map(|(x, r)| (x.info().ticket, reply(r)))
            .collect::<Vec<_>>(),
        s.parked
            .iter()
            .map(|(i, x)| (i, x.info().ticket))
            .collect::<Vec<_>>(),
    ));
    s
}
impl faults::Faults {
    pub fn trace_settle(&mut self, now: Time) -> faults::Settled {
        settled(now, self.settle(now))
    }
    pub fn trace_release(&mut self, x: &Exchange) -> Result<(Exchange, Reply), String> {
        let r = self.release(x);
        record((
            "release",
            x.info().ticket,
            r.as_ref().map(|(_, r)| reply(r)),
        ));
        r
    }
    pub fn trace_new(rows: Vec<faults::Row>) -> Result<Self, String> {
        record(("faults", &rows));
        let r = Self::new(rows);
        record(r.as_ref().err());
        r
    }
}
impl<E: Engine, C> Loaded<E, C> {
    pub fn trace_settle(&mut self, now: Time) -> faults::Settled {
        settled(now, self.settle(now))
    }
}
impl<E: Engine, C> Loaded<E, C>
where
    Self: Engine<Capability = Exchange>,
{
    pub fn trace_deliver(&mut self, x: &Exchange, r: Reply) -> Verdict {
        let input = reply(&r);
        let v = self.deliver(x, r);
        record(("deliver", x.info().ticket, input, v));
        v
    }
    pub fn trace_forget_turns(&mut self, n: u64) {
        self.forget_turns(n);
        record(("forget", n, self.retained_refused_len()));
    }
}
pub fn resolve(plan: &Plan, row: &LaunchRow, url: &str) -> Option<Request> {
    let result = launch::resolve(plan, row, url);
    record(("resolve", url, row, &result));
    result
}
pub fn requests(plan: &[u8], url: &str) -> Vec<Request> {
    let result = launch::requests(plan, url);
    record(("requests", url, payload(plan), &result));
    result
}
#[cfg(test)]
pub fn encode_for_plan(plan: &[u8]) -> Option<Vec<u8>> {
    let result = exls::encode_for_plan(plan);
    record(("manifest", payload(plan), &result));
    result
}
#[cfg(test)]
pub fn decode(
    bytes: &[u8],
    expected: Option<&[u8]>,
    clear: bool,
) -> Result<exls::ExlsManifest, String> {
    let result = exls::decode(bytes, expected, clear);
    record(("decode", bytes, expected.map(payload), clear, &result));
    result
}
#[cfg(test)]
pub fn encode(m: &exls::ExlsManifest) -> Result<Vec<u8>, String> {
    let result = exls::encode(m);
    record(("encode", m, &result));
    result
}
#[cfg(test)]
pub fn sha256_bytes(s: &[u8]) -> [u8; 32] {
    let result = exls::sha256_bytes(s);
    record(("sha", s, result));
    result
}
#[cfg(test)]
pub fn is_allowed_url(url: &str, clear: bool) -> bool {
    let result = exls::is_allowed_url(url, clear);
    record(("url", url, clear, result));
    result
}
impl<C> Loader<C> {
    pub fn trace_new(limit: usize) -> Self {
        record(("loader", limit));
        Self::new(limit)
    }
}
impl<E: Engine> Loaded<E> {
    pub fn trace_new(e: E, f: faults::Faults, limit: usize) -> Self {
        record(("loaded", limit));
        Self::new(e, f, limit)
    }
}
