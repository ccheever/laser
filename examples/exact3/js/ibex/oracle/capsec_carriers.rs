use super::*;
use std::io::Write;

#[test]
fn vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_CAPSEC_CARRIERS").unwrap()).unwrap();
    writeln!(
        f,
        "@export_abi\npub fn test_ibx_carriers() -> bool:\n\tfacets no_gc, fuel"
    )
    .unwrap();
    for status in 298..311 {
        writeln!(
            f,
            "\tif ibx_redirect({status})!={}: return false",
            is_redirect_status(status)
        )
        .unwrap();
    }
    for name in [
        "AuThOrIzAtIoN",
        "Cookie",
        "Proxy-Authorization",
        "a",
        "cookies",
        "proxy",
        "",
    ] {
        let mut headers = vec![(name.to_string(), String::new())];
        strip_cross_origin_credentials(&mut headers);
        writeln!(
            f,
            "\tif ibx_sensitive(b\"{name}\")!={}: return false",
            headers.is_empty()
        )
        .unwrap();
    }
    for prefix in [
        0,
        0x0a000000u32,
        0x64400000,
        0x64800000,
        0x7f000000,
        0xa9fe0000,
        0xac100000,
        0xac200000,
        0xc0000000,
        0xc0000200,
        0xc0586300,
        0xc0a80000,
        0xc6120000,
        0xc6140000,
        0xc6336400,
        0xcb007100,
        0xe0000000,
    ] {
        for ip in [prefix.wrapping_sub(1), prefix] {
            writeln!(
                f,
                "\tif ibx_ipv4({ip})!={}: return false",
                is_globally_routable_v4(ip.into())
            )
            .unwrap();
        }
    }
    for addr in [
        "::",
        "::1",
        "::192.0.2.1",
        "::ffff:8.8.8.8",
        "::ffff:127.0.0.1",
        "64:ff9b::808:808",
        "64:ff9b:1::1",
        "100::1",
        "2001:1::1",
        "2001:db8::1",
        "2001:4860::3",
        "2002::1",
        "3fff:fff::1",
        "3fff:1000::1",
        "fc00::1",
        "ff01::1",
    ] {
        let value: Ipv6Addr = addr.parse().unwrap();
        let n = u128::from(value);
        writeln!(
            f,
            "\tif ibx_ipv6(hi: {}, lo: {})!={}: return false",
            n >> 64,
            n as u64,
            is_globally_routable_v6(value)
        )
        .unwrap();
    }
    writeln!(f, "\treturn true").unwrap();
}

#[test]
fn first_location() {
    let headers = [("locations".into(),"miss".into()), ("LocATion".into(),"first".into()),
                   ("location".into(),"later".into())];
    assert_eq!(find_header(&headers,"location"),Some("first"));
    assert_eq!(find_header(&headers[..1],"location"),None);
}
