// Test-only access to the K arena. The original tests inject codes and
// refresh metadata and inspect the remaining keys after each response.
use super::*;
use crate::wire::{Request, Response};
use std::collections::HashMap;
const PRUNE_PER_REQUEST: usize = 8;
struct Code {
    client: String,
    redirect: String,
    challenge: String,
    subject: String,
    issued: Instant,
}
struct Provider {
    state: State,
    code_ttl: Duration,
    codes: HashMap<String, ()>,
    access: HashMap<String, ()>,
    expires: Vec<()>,
    refresh: HashMap<String, (String, String)>,
    inspected: usize,
    scan_past_live: bool,
}
impl Default for Provider {
    fn default() -> Self {
        Self::new(IdpConfig::default(), String::new()).unwrap()
    }
}
impl Provider {
    fn new(config: IdpConfig, issuer: String) -> io::Result<Self> {
        let state = State::new(config, &issuer)?;
        Ok(Self {
            code_ttl: Duration::from_nanos(state.m[6]),
            state,
            codes: Default::default(),
            access: Default::default(),
            expires: vec![],
            refresh: Default::default(),
            inspected: 0,
            scan_past_live: false,
        })
    }
    fn restore(
        &mut self,
        kind: u32,
        issued: u64,
        key: &str,
        client: &str,
        subject: &str,
        uri: &str,
        challenge: &str,
    ) {
        let s = &mut self.state;
        loop {
            if ffi::id_restore(
                &mut s.m,
                &mut s.db,
                kind,
                issued,
                key.as_bytes(),
                client.as_bytes(),
                subject.as_bytes(),
                uri.as_bytes(),
                challenge.as_bytes(),
            )
            .unwrap()
            {
                return;
            }
            s.db.resize(s.db.len() + 65536, 0);
        }
    }
    fn insert_code(&mut self, key: String, code: Code) {
        self.state.m[6] = self.code_ttl.as_nanos().try_into().unwrap();
        let issued = code
            .issued
            .duration_since(self.state.epoch)
            .as_nanos()
            .try_into()
            .unwrap();
        self.restore(
            1,
            issued,
            &key,
            &code.client,
            &code.subject,
            &code.redirect,
            &code.challenge,
        );
    }
    fn token(&mut self, form: Option<Vec<u8>>, faults: FaultConfig) -> Response {
        self.call(b"POST", b"/oauth/token", b"", form.as_deref(), faults, 2048)
    }
    fn respond(&mut self, req: Request, faults: FaultConfig) -> Response {
        self.call(
            req.method.as_bytes(),
            req.target.as_bytes(),
            req.bearer.as_deref().unwrap_or_default().as_bytes(),
            req.form.as_deref(),
            faults,
            0,
        )
    }
    fn call(
        &mut self,
        method: &[u8],
        target: &[u8],
        bearer: &[u8],
        form: Option<&[u8]>,
        faults: FaultConfig,
        mode: u32,
    ) -> Response {
        for (key, (client, subject)) in std::mem::take(&mut self.refresh) {
            self.restore(3, 0, &key, &client, &subject, "", "");
        }
        let answer = self.state.process(
            method,
            target,
            bearer,
            form,
            faults,
            mode | ((self.scan_past_live as u32) << 12),
        );
        self.inspected = self.state.m[8] as usize;
        let codes = self.state.rows(1);
        let access = self.state.rows(2);
        self.expires = vec![(); codes.len() + access.len() + self.state.rows(5).len()];
        self.codes = codes.into_iter().map(|r| (r.method, ())).collect();
        self.access = access.into_iter().map(|r| (r.method, ())).collect();
        let body = String::from_utf8(answer.data).unwrap();
        if answer.kind == 2 {
            return Response::Redirect(body);
        }
        let status = if answer.kind == 3 {
            faults.token_status.unwrap()
        } else {
            match answer.code {
                200 => "200 OK",
                400 => "400 Bad Request",
                401 => "401 Unauthorized",
                404 => "404 Not Found",
                500 => "500 Internal Server Error",
                _ => unreachable!(),
            }
        };
        Response::Content(status, "application/json", body)
    }
}
