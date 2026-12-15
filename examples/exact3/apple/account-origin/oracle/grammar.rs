use exact_apple_account_origin as rust;
use exact_auth_oauth::AuthConfig;
mod k {
    include!(env!("AO_BINDINGS"));
}
mod port {
    use exact_apple_account_origin::{
        decode_headers as wide_decode_headers, encode_headers as wide_encode_headers,
        read_record as wide_read_record, write_record as wide_write_record,
    };
    include!(concat!(env!("AO_ORACLE"), "/adapter/utf8.rs"));
    use super::AuthConfig;
    include!(concat!(env!("AO_ORACLE"), "/adapter/lossy.rs"));
    include!(concat!(env!("AO_ORACLE"), "/adapter/headers.rs"));
    include!(concat!(env!("AO_ORACLE"), "/adapter/record.rs"));
}
mod fixture {
    include!("fixture.rs.inc");
}
fn next(seed: &mut u64) -> usize {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*seed >> 32) as usize
}
fn main() {
    let mut seed = 417u64;
    let mut accepted = [0; 2];
    let mut total = 0;
    let texts = [
        "",
        "é",
        "a",
        "🐦",
        "a\nb",
        "\0",
        "\r",
        "\t",
        "\u{7f}",
        "\u{80}",
        "\u{9f}",
        "\u{a0}",
        "one two",
        "  ",
        ".x",
        "openid",
        "notes.key",
        "auth.access_token",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    ];
    let pick = |v: usize| texts[v % texts.len()].to_string();
    let base = fixture::config();
    for i in 0..1_000_000 {
        let mut fields = Vec::new();
        for _ in 0..next(&mut seed) % 5 {
            fields.push((pick(next(&mut seed)), pick(next(&mut seed))));
        }
        let mut bytes = rust::encode_headers(&fields);
        assert_eq!(port::encode_headers(&fields), bytes, "{i} {fields:?}");
        let n = bytes.len();
        match i % 4 {
            0 if n > 0 => bytes[next(&mut seed) % n] = ((i / 4) % 256) as u8,
            1 => bytes.truncate(next(&mut seed) % (n + 1)),
            2 => bytes.extend_from_slice(&next(&mut seed).to_le_bytes()),
            _ => {}
        }
        assert_eq!(
            port::lossy(&bytes),
            String::from_utf8_lossy(&bytes),
            "{i} {bytes:?}"
        );
        assert_eq!(
            port::view_text(&bytes),
            std::str::from_utf8(&bytes).map_err(|e| format!("{e}; supply UTF-8")),
            "{i} {bytes:?}"
        );
        let decoded = rust::decode_headers(&bytes);
        assert_eq!(port::decode_headers(&bytes), decoded, "{i} {bytes:?}");
        accepted[0] += decoded.is_some() as u32;
        let mut config = base.clone();
        config.scopes = (0..next(&mut seed) % 4)
            .map(|_| pick(next(&mut seed)))
            .collect();
        let grants: Vec<_> = fields.iter().map(|x| x.0.clone()).collect();
        let replacement = pick(next(&mut seed));
        match i % 12 {
            0 => config.issuer = replacement,
            1 => config.authorization_endpoint = replacement,
            2 => config.token_endpoint = replacement,
            3 => config.client_id = replacement,
            4 => config.callback_uri = replacement,
            5 => config.access_secret = replacement,
            6 => config.token_endpoint.push_str("?code=ignored"),
            _ => {}
        }
        let mut record = rust::write_record(&config, &grants);
        assert_eq!(
            port::write_record(&config, &grants),
            record,
            "{i} {config:?} {grants:?}"
        );
        if i % 5 == 0 {
            let n = next(&mut seed) % (record.len() + 1);
            if record.is_char_boundary(n) {
                record.truncate(n);
            }
        }
        let a = rust::read_record(&record);
        let b = port::read_record(&record);
        match (a, b) {
            (Err(x), Err(y)) if x == y => {}
            (Ok((x, g)), Ok((y, h)))
                if g == h
                    && x.scopes == y.scopes
                    && x.issuer == y.issuer
                    && x.authorization_endpoint == y.authorization_endpoint
                    && x.token_endpoint == y.token_endpoint
                    && x.client_id == y.client_id
                    && x.callback_uri == y.callback_uri
                    && x.access_secret == y.access_secret =>
            {
                accepted[1] += 1
            }
            (x, y) => panic!("case {i} {record:?} Rust {x:?}, K {y:?}"),
        }
        total += 1;
    }
    println!("{total} {} {}", accepted[0], accepted[1]);
}
