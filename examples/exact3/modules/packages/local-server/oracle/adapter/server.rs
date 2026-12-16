pub use crate::callback::{
    LoopbackOAuthServer, OAuthCallbackHit, CONNECTION_DEADLINE, MAX_HTTP_REQUEST_BYTES,
    MAX_REDIRECT_URI_BYTES,
};

use crate::{loopback_origin, LocalServerError, LocalServerSession, PACKAGE_ID};
use exact_module_door::lease::{Admission, HostCoordinatorRegistry, LeaseId};
use exact_module_door::{CallOrigin, DoorError, ModuleDoor};
use serde_json::Value as Json;
use std::collections::BTreeMap;
use std::time::Duration;

/// A host call's outcome: its reply, or the request still pending in the door
/// (queued behind a held resource, or awaiting a host event).
#[derive(Clone, Debug, PartialEq)]
pub enum HostReply {
    Done(Json),
    Pending { request_id: u64 },
}

/// An admitted operation with its arguments, run once its lease is held.
struct Operation {
    words: [u64; 6],
    bytes: Vec<u8>,
}

impl Operation {
    fn new(tag: u32, number: u64, host: &str, path: &str, nonce: &str) -> Self {
        let size = host
            .len()
            .checked_add(path.len())
            .and_then(|n| n.checked_add(nonce.len()))
            .unwrap();
        let mut bytes =
            vec![0; u32::try_from(size).expect("packet exceeds K slice limit") as usize];
        let mut words = [0; 6];
        assert!(ls_packet(
            tag,
            number,
            host.as_bytes(),
            path.as_bytes(),
            nonce.as_bytes(),
            &mut words,
            &mut bytes
        )
        .unwrap());
        Self { words, bytes }
    }
    fn part(&self, index: usize) -> &str {
        let a = [0, self.words[3], self.words[4]][index];
        std::str::from_utf8(&self.bytes[a as usize..self.words[3 + index] as usize]).unwrap()
    }
    // ModuleDoor takes a BTreeMap for arguments and serde_json::Value for replies.
    // Materialize the same K field stream into either foreign container.
    fn fields<'a>(
        &'a self,
        reply: bool,
        id: u64,
        address: &'a str,
    ) -> impl Iterator<Item = (String, Json)> + 'a {
        (0..).map_while(move |i| {
            let mut key = [0; 16];
            let field = ls_field(self.words[0] as u32, reply, i, &mut key).unwrap();
            let value = match field >> 8 {
                0 => return None,
                1 => Json::from(self.part(0)),
                2 => Json::from(self.words[1]),
                3 => Json::from(id),
                4 => Json::from(address),
                _ => unreachable!(),
            };
            Some((crate::string(&key[..(field & 255) as usize]), value))
        })
    }
}
use crate::{k::*, Slots};
fn door_text(tag: u32, id: u64, host: &str, detail: &str) -> (String, String) {
    let mut code = [0; 32];
    let mut message = vec![0; crate::capacity(5, host.len() + detail.len())];
    let sizes = ls_door_error(tag, id, host.as_bytes(), detail.as_bytes(),
                              &mut code, &mut message).unwrap();
    (crate::string(&code[..sizes as u32 as usize]),
     crate::string(&message[..(sizes >> 32) as usize]))
}

type Reply = Result<Json, DoorError>;
type Woken = Vec<(u64, LeaseId)>;
#[derive(Default)]
pub struct LocalServerNativeHost {
    state: [u64; 2],
    session: LocalServerSession,
    servers: Slots<LoopbackOAuthServer>,
    queued: Slots<Operation>,
    resumed: Slots<Reply>,
    #[cfg(test)]
    pub(crate) refused_oauth: Vec<std::net::SocketAddr>,
}
impl LocalServerNativeHost {
    pub fn new_real() -> Self {
        Self::default()
    }
    pub fn is_destroyed(&self) -> bool {
        ls_native(&mut self.state.clone(), 0, 0, 0, false).unwrap() != 0
    }
    pub fn active_listener_count(&self) -> usize {
        ls_native(
            &mut self.state.clone(),
            1,
            self.session.active_listener_count() as u64,
            self.servers.count(),
            false,
        )
        .unwrap() as usize
    }
    pub fn queued_call_count(&self) -> usize {
        self.queued.count() as usize
    }
    pub fn take_resumed(&mut self, request_id: u64) -> Option<Reply> {
        self.resumed.take(request_id)
    }
    pub fn bind_loopback(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        host: &str,
        port: u16,
    ) -> Result<HostReply, DoorError> {
        self.call(d, c, owner, Operation::new(1, port.into(), host, "", ""))
    }
    pub fn close_listener(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        listener_id: u64,
    ) -> Result<HostReply, DoorError> {
        self.call(d, c, owner, Operation::new(2, listener_id, "", "", ""))
    }
    pub fn bind_oauth_callback(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        host: &str,
        path: &str,
        nonce: &str,
    ) -> Result<HostReply, DoorError> {
        match ls_preflight(host.as_bytes(), path.as_bytes(), nonce.is_empty(), true).unwrap() {
            0 => self.call(d, c, owner, Operation::new(3, 0, host, path, nonce)),
            5 => {
                let (code, message) = door_text(1, 0, &crate::debug_text(0, host), "");
                Err(DoorError::Custom { code, message })
            }
            6 => {
                let (field, reason) = door_text(4, 0, "", "");
                Err(DoorError::InvalidArgument { field, reason })
            }
            _ => {
                let ip = crate::validate_loopback_ip(host).unwrap();
                let LocalServerError::InvalidArgument(reason) =
                    crate::callback::validate_redirect(ip, path).unwrap_err()
                else {
                    unreachable!()
                };
                Err(DoorError::InvalidArgument {
                    field: "callbackPath".into(),
                    reason,
                })
            }
        }
    }
    pub fn await_oauth_callback(
        &self,
        id: u64,
        timeout: Duration,
    ) -> Result<OAuthCallbackHit, LocalServerError> {
        let server = self.servers.get(id);
        match ls_await(self.is_destroyed(), server.is_some()).unwrap() {
            1 => Err(LocalServerError::Destroyed),
            2 => Err(crate::io("unknown OAuth listener id")),
            3 => server.unwrap().await_callback(timeout),
            _ => unreachable!(),
        }
    }
    pub fn resume(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        woken: Woken,
    ) -> Vec<(u64, Reply)> {
        let mut ready: Vec<_> = woken.into_iter().map(|i| i.0).collect();
        let mut cursor = [0];
        let mut replies = vec![];
        loop {
            let slot = ls_resume(&mut self.queued.ids, &ready, &mut cursor).unwrap();
            if slot == 0 {
                break;
            }
            let id = ready[cursor[0] as usize - 1];
            let op = self.queued.values.remove(slot as usize - 1);
            let (r, more) = self.execute(d, c, id, op);
            ready.extend(more.into_iter().map(|i| i.0));
            replies.push((id, r));
        }
        replies
    }
    pub fn destroy(&mut self, d: &mut ModuleDoor, c: &mut HostCoordinatorRegistry) {
        let mut phase = 0;
        loop {
            phase = ls_destroy(
                &mut self.state,
                phase,
                self.queued.count(),
                self.servers.count(),
            )
            .unwrap();
            match phase {
                1 => {
                    self.queued.take(self.queued.ids[1]);
                }
                2 => self.session.destroy(),
                3 => self.servers.take(self.servers.ids[1]).unwrap().shutdown(),
                4 => {
                    d.destroy(c);
                    break;
                }
                _ => unreachable!(),
            }
        }
    }
    pub fn run_canonical_scenario(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
    ) -> Result<(Json, Json), DoorError> {
        let mut step = 0;
        let mut replies: Vec<Json> = vec![];
        let mut pending = None;
        loop {
            step = ls_scenario(step, pending.is_some()).unwrap();
            let r = match step {
                1 => self.bind_loopback(d, c, 1, "127.0.0.1", 0)?,
                2 => {
                    self.close_listener(d, c, 1, replies[0]["listenerId"].as_u64().unwrap_or(1))?
                }
                3 => {
                    self.destroy(d, c);
                    return Ok((replies.remove(0), replies.remove(0)));
                }
                _ => {
                    let (code, message) = door_text(3, pending.unwrap(), "", "");
                    return Err(DoorError::Custom { code, message });
                }
            };
            match r {
                HostReply::Pending { request_id } => pending = Some(request_id),
                HostReply::Done(v) => replies.push(v),
            }
        }
    }
    fn call(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        op: Operation,
    ) -> Result<HostReply, DoorError> {
        let mut name_buf = [0; 32];
        let spec = ls_operation(
            u32::try_from(op.words[0]).unwrap(),
            op.words[1].try_into().unwrap(),
            &mut name_buf,
        )
        .unwrap();
        let name = std::str::from_utf8(&name_buf[..(spec & 0xffff_ffff) as usize]).unwrap();
        let args: BTreeMap<_, _> = op.fields(false, op.words[2], "").collect();
        let (ctx, admit) = d.admit_call(
            c,
            PACKAGE_ID,
            name,
            &args,
            owner,
            CallOrigin::App,
            false,
            true,
            false,
            None,
            None,
        )?;
        let id = ctx.request_id;
        if !ls_admit(match admit {
            Admission::Acquired(_) => 1,
            Admission::Inherited(_) => 2,
            Admission::Queued(_) => 3,
        })
        .unwrap()
        {
            self.queued.put(id, op);
            return Ok(HostReply::Pending { request_id: id });
        }
        let (r, ready) = self.execute(d, c, id, op);
        for (rid, value) in self.resume(d, c, ready) {
            self.resumed.put(rid, value)
        }
        r.map(HostReply::Done)
    }
    fn execute(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        req: u64,
        op: Operation,
    ) -> (Reply, Woken) {
        let tag = u32::try_from(op.words[0]).unwrap();
        let port = u16::try_from(op.words[1]).unwrap();
        let mut id = op.words[2];
        let (host, path, nonce) = (op.part(0), op.part(1), op.part(2));
        let mut closed_tcp = false;
        let mut step = 0;
        let mut ready = vec![];
        let mut error = None;
        let mut server = None;
        let mut value = Json::Null;
        let mut accepted = Ok(());
        loop {
            step = ls_execute(tag, step, error.is_none() && accepted.is_ok()).unwrap();
            match step {
                1 => match self.session.bind_loopback(host, port) {
                    Ok((i, a)) => {
                        id = i;
                        value = Json::Object(op.fields(true, id, &loopback_origin(a)).collect());
                    }
                    Err(e) => error = Some(e),
                },
                2 => closed_tcp = self.session.close_listener(id),
                3 => match LoopbackOAuthServer::bind(host, 0, path, nonce) {
                    Ok(s) => {
                        id = crate::issued(|wrap| ls_native(&mut self.state, 2, 0, 0, wrap).unwrap());
                        value = Json::Object(op.fields(true, id, &s.redirect_uri()).collect());
                        server = Some(s);
                    }
                    Err(e) => error = Some(e),
                },
                4 => {
                    let oauth = self.servers.take(id);
                    value = Json::Bool(ls_closed(closed_tcp, oauth.is_some()).unwrap());
                    if let Some(mut s) = oauth {
                        s.shutdown()
                    }
                }
                5 => (accepted, ready) = d.deliver_reply_waking(c, req, &Ok(value.clone())),
                6 => {
                    let e = error.take().unwrap();
                    let (code, message) = match e {
                        LocalServerError::NonLoopbackRefused(h) => {
                            door_text(1, 0, &crate::debug_text(0, &h), "")
                        }
                        e => door_text(2, 0, &crate::debug_text(0, host), &debug_error(&e)),
                    };
                    let (r, w) = d.deliver_reply_waking(c, req, &Err(code.clone()));
                    ready = w;
                    accepted = r.and(Err(DoorError::Custom { code, message }));
                }
                7 => {
                    self.session.close_listener(id);
                }
                8 => {
                    let mut s = server.take().unwrap();
                    s.shutdown();
                    #[cfg(test)]
                    self.refused_oauth.push(s.local_addr());
                }
                9 => {
                    crate::issued(|wrap| ls_native(&mut self.state, 3, 0, 0, wrap).unwrap());
                    self.servers.put(id, server.take().unwrap());
                }
                10 => return (Err(accepted.unwrap_err()), ready),
                11 => return (Ok(value), ready),
                _ => unreachable!(),
            }
        }
    }
}

fn debug_error(error: &LocalServerError) -> String {
    use LocalServerError::*;
    let (tag, s) = match error {
        NonLoopbackRefused(s) => (1, s.as_str()),
        InvalidPipeName(s) => (2, s.as_str()),
        InvalidSocketPath(s) => (3, s.as_str()),
        Destroyed => (4, ""),
        InvalidArgument(s) => (5, s.as_str()),
        Io(s) => (6, s.as_str()),
    };
    crate::debug_text(tag, s)
}
