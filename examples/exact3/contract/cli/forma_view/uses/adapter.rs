use crate::fv::Loan;
use serde_json::Value;
pub fn lookup<'a>(
    name: &str,
    icons: impl ExactSizeIterator<Item = &'a str>,
    params: impl Iterator<Item = &'a str>,
) -> Loan {
    let mut l = Loan::default();
    l.text(name);
    l.num(icons.len().try_into().unwrap());
    for item in icons.chain(params) {
        l.text(item);
    }
    l
}
pub fn error(reason: &str) -> Loan {
    let mut l = Loan::default();
    l.text(reason);
    l
}
pub fn sites(token: &str, aliases: Value, files: Value, digest: Value, sites: Value) -> Loan {
    let mut l = Loan::default();
    l.text(token);
    for value in [aliases, files, digest, sites] {
        l.fragment(Some(value));
    }
    l
}
