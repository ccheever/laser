use super::{driver, json};
include!("pem_reference.rs");
pub fn compare(raw: &[u8], emit: bool) -> bool {
    let stock = decode_pem(raw);
    let k = driver::certificates(raw).map(|v| v.iter().map(<[u8]>::to_vec).collect::<Vec<_>>());
    assert_eq!(stock, k, "PEM {raw:?}");
    if emit {
        println!(
            "{}",
            json!(["pem", raw, stock.as_ref().ok(), stock.as_ref().err()])
        );
    }
    stock.is_ok()
}
pub fn cases() {
    let section =
        |ty: &str, value: &str| format!("-----BEGIN {ty}-----\n{value}\n-----END {ty}-----");
    let cert = |value: &str| section("CERTIFICATE", value);
    for value in [
        "",
        "AA",
        "AAA",
        "AAAA",
        "AA==",
        "YQ==",
        "YR==",
        "YWI=",
        "YWJj",
        "YWJjZA",
        "ABCDXw==",
        "AA//++",
        "A",
        "A=",
        "===",
        "====",
        "=AAA",
        "A=AA",
        "AA=A",
        "AA===",
        "=AAAA?",
        "=AAAAAAA?",
        "=AAAAAAAA",
        "AAA=AAAA",
        "ABCD=A",
        "AAA=AAAAA",
        "A\nB\rC\r\nD",
        "a\tb\u{b}c\u{c}d ",
        "Zm9vYmFyYmF6",
        "!",
        "ä",
    ] {
        compare(cert(value).as_bytes(), true);
    }
    let c = cert("dGVzdA==");
    for ty in [
        "OTHER",
        "PUBLIC KEY",
        "RSA PRIVATE KEY",
        "PRIVATE KEY",
        "EC PRIVATE KEY",
        "X509 CRL",
        "CERTIFICATE REQUEST",
        "ECHCONFIG",
        "certificate",
    ] {
        compare(format!("{}\n{c}", section(ty, "!")).as_bytes(), true);
        compare(format!("{}\n{c}", section(ty, "Zg==")).as_bytes(), true);
    }
    for s in [
        "".into(),
        "text".into(),
        "-----BEGIN X----".into(),
        "-----BEGIN X------".into(),
        "-----BEGIN X-----".into(),
        "-----BEGIN CERTIFICATE-----\nAAAA\n-----END OTHER-----".into(),
        "-----BEGIN CERTIFICATE-----\n-----END CERTIFICATE-----".into(),
        format!("{c}\n{c}\n{c}"),
        format!("{c}\n-----BEGIN X-----"),
        format!("junk\n{c}trailing garbage"),
        c.replace("-----\n", "-----    \n"),
        c.replace("-----\n", "-----\t\n"),
        c.replace("-----\n", "- - - - -\n"),
        c.replace('\n', "\r"),
        c.replace('\n', "\r\n"),
        format!("-----BEGIN UNKNOWN-----\nYQ==\n{c}"),
        format!("{c}\n{}", cert("?")),
    ] {
        compare(s.as_bytes(), true);
    }
    compare(b"-----BEGIN \xff---", true);
    compare(b"-----BEGIN \xff-----\n", true);
    compare(
        b"-----BEGIN CERTIFICATE-----\n\xff\n-----END CERTIFICATE-----",
        true,
    );
}
