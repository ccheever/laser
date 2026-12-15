// Proxy only in the oracle build. All decisions and state come from the
// unmodified library. The tests drive the same host and fixture sequence.
use serde_json::json;
use std::{
    io::{self, BufRead, Write},
    ops::{Deref, DerefMut},
    path::Path,
};
pub use stock::*;

fn capture(v: serde_json::Value) {
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var_os("MCP_REF").unwrap())
        .unwrap();
    writeln!(f, "{}", v).unwrap();
}
pub struct McpSession<H>(stock::McpSession<H>);
impl<H> Deref for McpSession<H> {
    type Target = stock::McpSession<H>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl<H> DerefMut for McpSession<H> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl<H: OperationHost> McpSession<H> {
    pub fn new(
        manifest: contract::agent_manifest::AgentManifest,
        policy: OwnedDelegationPolicy,
        id: impl Into<String>,
        host: H,
    ) -> Self {
        Self(stock::McpSession::new(manifest, policy, id, host))
    }
    pub fn handle_line(&mut self, s: &str) -> Option<String> {
        let v = self.0.handle_line(s);
        let u = self.budget_usage();
        capture(json!([
            std::thread::current().name(),
            s,
            v,
            [
                u.calls,
                u.commits,
                u.changed_rows,
                u.changed_fields,
                self.commit_epoch()
            ],
            self.audit_log().back(),
            self.commit_audit_log().back()
        ]));
        v
    }
    pub fn serve_stdio<R: BufRead, W: Write>(&mut self, mut r: R, mut w: W) -> io::Result<()> {
        let mut raw = Vec::new();
        r.read_to_end(&mut raw)?;
        let mut out = Vec::new();
        self.0.serve_stdio(&raw[..], &mut out)?;
        capture(json!([
            std::thread::current().name(),
            String::from_utf8(raw).unwrap(),
            std::str::from_utf8(&out).unwrap()
        ]));
        w.write_all(&out)
    }
}

pub struct DevPreflightSession(stock::DevPreflightSession);
impl DevPreflightSession {
    pub fn new(path: impl AsRef<Path>) -> io::Result<Self> {
        stock::DevPreflightSession::new(path).map(Self)
    }
    pub fn with_budget(path: impl AsRef<Path>, budget: SessionBudget) -> io::Result<Self> {
        stock::DevPreflightSession::with_budget(path, budget).map(Self)
    }
    pub fn handle_line(&mut self, s: &str) -> Option<String> {
        let v = self.0.handle_line(s);
        capture(json!([
            std::thread::current().name(),
            s,
            v,
            [self.0.usage().calls, 0, 0, 0, 0],
            null,
            null
        ]));
        v
    }
    pub fn serve_stdio<R: BufRead, W: Write>(&mut self, mut r: R, mut w: W) -> io::Result<()> {
        let mut raw = Vec::new();
        r.read_to_end(&mut raw)?;
        let mut out = Vec::new();
        self.0.serve_stdio(&raw[..], &mut out)?;
        capture(json!([
            std::thread::current().name(),
            String::from_utf8(raw).unwrap(),
            std::str::from_utf8(&out).unwrap()
        ]));
        w.write_all(&out)
    }
}
