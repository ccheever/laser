// Instantiate exactly the same typed host and observations for both libraries.
use exact_agent_mcp::*;
use exact_operation::{EffectCeiling, Held, Reads, Value as Atom};
use std::collections::BTreeMap;

struct Host;
impl<'a> Reads<'a> for &'a Host {
    type Row = u32;
    type Error = &'static str;
    fn key(&self, _: u16, _: &[Atom<'a>]) -> Result<Held<Option<u32>>, Self::Error> {
        unreachable!()
    }
    fn field(&self, _: u32, _: u32) -> Option<Atom<'a>> {
        unreachable!()
    }
}
impl OperationHost for Host {
    type Row = u32;
    type ReadError = &'static str;
    type Snapshot<'a> = &'a Host;
    fn snapshot(&self) -> Self::Snapshot<'_> {
        self
    }
    fn approve(&self, _: &ApprovalRequest<'_>) -> Result<(), String> {
        unreachable!()
    }
    fn commit(&mut self, _: &str, _: &[CommittedChange]) -> Result<(), String> {
        unreachable!()
    }
    fn query(&self, r: &QueryRequest<'_>) -> Result<QueryPage, String> {
        Ok(QueryPage {
            rows: vec![],
            next_cursor: r.cursor.map(str::to_owned),
        })
    }
}
pub struct Sessions(McpSession<Host>, DevPreflightSession, McpSession<Host>);
impl Sessions {
    pub fn new() -> Self {
        let plan = contract::compile(super::APP).unwrap();
        let m = contract::agent_manifest::agent_manifest(&plan).unwrap();
        let b = SessionBudget {
            max_calls: u64::MAX,
            ..Default::default()
        };
        let mut normal = McpSession::new(
            m,
            OwnedDelegationPolicy {
                ceiling: EffectCeiling::ReadOnlyOnly,
                allowed_collections: None,
                max_changed_rows: 0,
                max_changed_fields: 0,
            },
            "diff",
            Host,
        );
        normal.set_session_budget(b);
        normal
            .register_query(RegisteredQuery {
                name: "q".into(),
                description: String::new(),
                read_collections: vec![0],
                params: vec![],
            })
            .unwrap();
        let mut dev = DevPreflightSession::with_budget(".", b).unwrap();
        let init = r#"{"id":0,"jsonrpc":"2.0","method":"initialize"}"#;
        normal.handle_line(init).unwrap();
        dev.handle_line(init).unwrap();
        let routes = contract::compile(super::ROUTES).unwrap();
        let manifest = contract::agent_manifest::agent_manifest(&routes).unwrap();
        let routed = McpSession::new(
            manifest,
            OwnedDelegationPolicy {
                ceiling: EffectCeiling::ReadOnlyOnly,
                allowed_collections: None,
                max_changed_rows: 0,
                max_changed_fields: 0,
            },
            "routed",
            Host,
        );
        Sessions(normal, dev, routed)
    }
    pub fn rpc(&mut self, line: &str) -> (Option<String>, Option<String>) {
        (self.0.handle_line(line), self.1.handle_line(line))
    }
    pub fn stream(&mut self, raw: &[u8]) -> (Vec<u8>, Vec<u8>) {
        let (mut a, mut b) = (Vec::new(), Vec::new());
        self.0.serve_stdio(raw, &mut a).unwrap();
        self.1.serve_stdio(raw, &mut b).unwrap();
        (a, b)
    }
    pub fn cursor(&mut self, line: &str) -> Option<String> {
        self.0.handle_line(line)
    }
    pub fn context(
        &mut self,
        route: &str,
        key: &str,
        val: &str,
        n: usize,
    ) -> [Result<(), String>; 2] {
        let mut query_params = BTreeMap::new();
        if !key.is_empty() {
            query_params.insert(key.into(), val.into());
        }
        let ctx = ContextSnapshot {
            active_route: route.into(),
            query_params,
            selection: vec![val.into(); n],
        };
        [
            self.0.set_context(Some(ctx.clone())),
            self.2.set_context(Some(ctx)),
        ]
        .map(|r| r.map_err(|e| format!("{e:?} {e}")))
    }
}
