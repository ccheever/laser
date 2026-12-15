use crate::dependency::{self as k, LaserError};
use crate::reply::Wire;
use crate::*;
pub fn call(
    f: impl Fn(&[u8], &mut [u8]) -> Result<i64, LaserError>,
    src: &[u8],
) -> Result<String, String> {
    let mut dst = vec![0; src.len().max(128)];
    loop {
        let n = f(src, &mut dst).expect("K schema trap");
        match n {
            -1 => dst.resize(dst.len().checked_mul(2).unwrap(), 0),
            -2 => panic!("invalid schema input"),
            _ => {
                dst.truncate(if n < 0 {
                    usize::try_from(-3 - n).unwrap()
                } else {
                    usize::try_from(n).unwrap()
                });
                let text = String::from_utf8(dst).unwrap();
                return if n < 0 { Err(text) } else { Ok(text) };
            }
        }
    }
}

pub fn fields(mut text: &str) -> Vec<String> {
    let mut rows = Vec::new();
    while !text.is_empty() {
        let n = usize::from_str_radix(&text[..8], 16).unwrap();
        rows.push(text[8..8 + n].to_string());
        text = &text[8 + n..];
    }
    rows
}

fn diagnostics(text: String) -> String {
    let v = fields(&text);
    let errors = v
        .chunks_exact(4)
        .map(|d| (&d[0], &d[1], &d[2], &d[3]))
        .collect::<Vec<_>>();
    call(k::door_diagnostics, &errors.ms_bytes()).unwrap()
}
impl Store {
    pub fn support_table(&self, schemas: &[ModuleSchema]) -> Result<(), String> {
        let v =
            call(k::ms_host_support_table_generate, &schemas.ms_bytes()).map_err(diagnostics)?;
        self.upload(v.as_bytes());
        Ok(())
    }
}
impl ModuleDoor {
    pub(crate) fn support(
        &self,
        p: u64,
        pkg: &str,
        provider: &str,
        slice: &str,
        options: &BTreeMap<String, String>,
    ) -> DeclaredSupportStatus {
        let k = &self.session;
        let wire = k.load(k.get(k.nth(127, 0), 0));
        let input = (Wire(&wire), (pkg, provider, slice, self.target), options).ms_bytes();
        match call(k::ms_host_support_table_evaluate_declared_support, &input) {
            Ok(_) => DeclaredSupportStatus::Supported {
                binding: k.text(k.get(p, 5)),
            },
            Err(reason) => DeclaredSupportStatus::DeclaredRefusal { reason },
        }
    }
}

pub(crate) fn trace_error(error: &DoorError) -> String {
    use DoorError::*;
    let (tag, a, b, id): (u64, &str, &str, u64) = match error {
        DeclaredRefusal { package_id, reason } => (1, package_id, reason, 0),
        Unlinked { package_id, slice } => (2, package_id, slice, 0),
        GrantDenied { capability } => (3, capability, "", 0),
        PathScopeDenied { capability, path } => (4, capability, path, 0),
        UrlScopeDenied { capability, url } => (5, capability, url, 0),
        UserActivationRequired { operation } => (6, operation, "", 0),
        ForegroundRequired { operation } => (7, operation, "", 0),
        InvalidArgument { field, reason } => (8, field, reason, 0),
        Busy { resource } => (9, resource, "", 0),
        ReentrancyError { reason } => (10, reason, "", 0),
        SyncMainCallRefused { operation } => (11, operation, "", 0),
        Cancelled { request_id } => (12, "", "", *request_id),
        StaleLease { lease_id } => (13, "", "", *lease_id),
        SessionDestroyed { session_id } => (14, "", "", *session_id),
        _ => unreachable!("not an admission error"),
    };
    call(k::door_error_debug, &(tag, a, b, id).ms_bytes()).unwrap()
}
