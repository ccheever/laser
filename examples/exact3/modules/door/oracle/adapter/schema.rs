use crate::dependency::{self as k, LaserError};
use crate::reply::Wire;
use crate::*;
use exact_module_schema::support::SupportRow;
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
        let mut f = fields(&v).into_iter();
        let mut rows = Vec::new();
        while let Some(package_id) = f.next() {
            let provider = f.next().unwrap();
            let slice = f.next().unwrap();
            let target = Target::ALL[f.next().unwrap().parse::<usize>().unwrap()];
            let status = match f.next().unwrap().as_str() {
                "0" => DeclaredSupportStatus::Supported {
                    binding: f.next().unwrap(),
                },
                "1" => DeclaredSupportStatus::DeclaredRefusal {
                    reason: f.next().unwrap(),
                },
                _ => unreachable!(),
            };
            let min_os = (f.next().unwrap() == "1").then(|| f.next().unwrap());
            let mut predicates = Vec::new();
            while f.next().unwrap() == "1" {
                let field = f.next().unwrap();
                let n = f.next().unwrap().parse().unwrap();
                predicates.push(SupportPredicate {
                    field,
                    allowed_values: f.by_ref().take(n).collect(),
                });
            }
            let receipt_class = [
                ReceiptClass::Unattended,
                ReceiptClass::Attended,
                ReceiptClass::PeripheralRig,
            ][f.next().unwrap().parse::<usize>().unwrap()];
            let target_schema_digest = f.next().unwrap();
            rows.push(SupportRow {
                package_id,
                provider,
                slice,
                target,
                status,
                min_os,
                predicates,
                receipt_class,
                target_schema_digest,
            });
        }

        // The entire ordered support table (including the digests) stays
        // in K. The session only needs its compact index for admission.
        let token = self.save(&rows.ms_bytes());
        self.call(127, &[token]);
        for row in rows {
            let (ok, text) = match row.status {
                DeclaredSupportStatus::Supported { binding } => (1, binding),
                DeclaredSupportStatus::DeclaredRefusal { reason } => (0, reason),
            };
            self.call(
                83,
                &[
                    self.name(&row.package_id),
                    self.name(&row.provider),
                    self.name(&row.slice),
                    row.target as u64,
                    ok,
                    self.name(&text),
                ],
            );
        }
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
