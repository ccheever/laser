// For runtime comparison only. The two calls receive the same byte strings.
use exact_apple_auth::{answer, exact_apple_auth_sheet_scheme, read_answer, SheetEnd};
use exact_auth_oauth::AuthError;
use exact_secrets::SecretError;
#[path = "../tests/support/mod.rs"]
mod support;
use exact_apple_auth::KeychainBackend;
include!(env!("AA_BINDING"));

#[allow(dead_code)]
mod adapted {
    use crate::ffi;
    include!("adapter/sheet.rs");
}

struct Rand(u64);
impl Rand {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn pick<'a>(&mut self, parts: &'a [&'a str]) -> &'a str {
        parts[self.next() % parts.len()]
    }
}
fn main() {
    let mut r = Rand(0xacefabcd);
    let mut seen = [0usize; 5];
    let mut clean = vec![0; 1024];
    let mut host = vec![0; 4096];
    let mut temp = vec![0; 4096];
    let mut seen_read = [0usize; 2];
    let mut seen_answer = [0usize; 3];
    let mut seen_ns = [0usize; 3];
    let mut seen_name = [0usize; 2];
    let mut ns_rng = Rand(0x103ea);
    let ops = support::Double::default();
    for i in 0..1_000_000 {
        let mut name = "x".repeat([0, 1, 2, 63, 64, 65, ns_rng.next() % 77][i % 7]);
        if !name.is_empty() {
            let p = ns_rng.next() % name.len();
            name.replace_range(
                p..p + 1,
                ns_rng.pick(&[".", "-", "_", "0", "a", "Z", "/", "é", "\0", " "]),
            );
        }
        let app = format!(
            "{}{}",
            ns_rng.pick(&["", ".", "id", "💡", "app/", "a\0"]),
            ns_rng.pick(&["", "x", "auth.app", "a/b"])
        );
        // Keep both seeded streams stable while varying the first byte.
        let app = match i % 101 {
            0 => "/x".to_owned(),
            1 => "\0".to_owned(),
            2 => "/".to_owned(),
            3 => "\0id".to_owned(),
            _ => app,
        };
        let expected = match KeychainBackend::in_directory(
            ops.clone(),
            &app,
            &name,
            std::path::Path::new("."),
        ) {
            Ok(_) => 20,
            Err(SecretError::InvalidName(s)) if s == "name the app by its bundle identifier" => 30,
            Err(SecretError::InvalidName(_)) => 26,
            Err(e) => panic!("{e:?}"),
        };
        let code = ffi::aa_namespace(app.as_bytes(), name.as_bytes(), true, true).unwrap();
        assert_eq!(code, expected, "namespace {i} {app:?} {name:?}");
        seen_ns[match code {
            20 => 0,
            26 => 1,
            30 => 2,
            _ => unreachable!(),
        }] += 1;
        let valid = exact_secrets::check_name(&name).is_ok();
        let request = ffi::aa_record_step(0, 0, true, 0, name.as_bytes()).unwrap();
        assert_eq!(
            request,
            if valid { 3 } else { 26 },
            "record name {i} {name:?}"
        );
        seen_name[valid as usize] += 1;
        let scheme = r.pick(&[
            "notes", "App+v.1", "x", "HTTPS", "z", "abc", "a-b", "a", "", "x", "a9", "sms",
        ]);
        let path = r.pick(&[
            ":/oauth",
            "://login",
            "://[::1]:443/a",
            ":///",
            ":/é",
            ":/a b",
            "://",
            "://a:3",
            ":\0",
            ":/🪴",
            ":/x",
            ":/",
        ]);
        let field = r.pick(&[
            "",
            "",
            "",
            "",
            "?a=b",
            "?code",
            "?a=x&b=y",
            "?a&%61",
            "?s%74ate",
            "?z",
            "?a&a",
            "?a+b&%61%20b",
            "#frag",
        ]);
        let cb = format!("{scheme}{path}{field}");
        let redirect: String = url::form_urlencoded::byte_serialize(cb.as_bytes()).collect();
        let prefix = r.pick(&[
            "http:",
            "httPs://",
            "https:\\",
            " http:///",
            "h\tttp://",
            "ws://",
            "https://",
        ]);
        let hostname = r.pick(&[
            "127.0.0.1",
            "x",
            "localhost",
            "é.fr",
            "@h",
            "x..y",
            "[::1]",
            "[:::]",
            "h:65536",
            "%2E",
            "127.1",
            "xn--bcher-kva.de",
            "a:",
            "x:0",
            "0x10",
            "h:65535",
            "",
        ]);
        let param = r.pick(&[
            "redirect_uri",
            "%72edirect_uri",
            "redirect_uri",
            "redirect_uri",
            "REDIRECT_URI",
            "redirect+uri",
            "redirect%5furi",
        ]);
        let suffix = r.pick(&[
            "&state=s",
            "",
            "#frag",
            "&redirect_uri=",
            "&",
            "%",
            "\r\n",
            "a",
        ]);
        let url = format!("{prefix}{hostname}/a?x=1&{param}={redirect}{suffix}");
        let cap = r.next() % 24;
        let mut a = [0xa5; 32];
        let mut b = a;
        let mut x = cb.clone().into_bytes();
        let mut y = url.into_bytes();
        match i % 50 {
            0 => x.push(255),
            1 => y.push(255),
            2..=8 => {
                let p = r.next() % y.len();
                y[p] = r.next() as u8;
            }
            _ => {}
        }
        let n = unsafe {
            exact_apple_auth_sheet_scheme(
                x.as_ptr(),
                x.len(),
                y.as_ptr(),
                y.len(),
                a.as_mut_ptr(),
                cap,
            )
        };
        let actual = ffi::aa_sheet(
            &x,
            &y,
            false,
            &mut clean,
            &mut host,
            &mut temp,
            &mut b[..cap],
        )
        .unwrap();
        assert_eq!((actual, b), (n as i64, a), "case {i} {x:?} {y:?}");
        let mut projected = [0xa5; 32];
        let result = unsafe {
            adapted::exact_apple_auth_sheet_scheme(
                x.as_ptr(), x.len(), y.as_ptr(), y.len(), projected.as_mut_ptr(), cap,
            )
        };
        assert_eq!((result, projected), (n, a), "projected {i} {x:?} {y:?}");
        seen[(-n).max(0) as usize] += 1;
        let end = [SheetEnd::Failed, SheetEnd::Cancelled, SheetEnd::Callback][r.next() % 3];
        let input = if i % 11 == 0 { "" } else { cb.as_str() };
        let mut output = [0u8; 256];
        let k = ffi::aa_answer(end as u32, input.as_bytes(), &mut output[..input.len()]).unwrap();
        let expected = match answer(end, input) {
            Ok(s) => {
                assert_eq!(&output[..s.len()], s.as_bytes());
                s.len() as i64
            }
            Err(AuthError::AccessDenied) => -1,
            Err(AuthError::AuthorizationRefused) => -2,
            _ => unreachable!(),
        };
        assert_eq!(k, expected, "answer {i} {input:?}");
        seen_answer[(-k).max(0) as usize] += 1;
        let data = if i % 2 == 0 { &mut x } else { &mut y };
        let pos = r.next() % data.len();
        data[pos] = (i % 256) as u8;
        let read = match read_answer(Ok(data.clone()), "auth.subject") {
            Ok(Some(_)) => 20,
            Err(SecretError::InvalidData(_)) => 28,
            _ => panic!(),
        };
        assert_eq!(
            ffi::aa_read(true, 0, data).unwrap(),
            read,
            "read {i} {data:?}"
        );
        seen_read[(read == 20) as usize] += 1;
    }
    println!("{{\"sheet\":{seen:?},\"answer\":{seen_answer:?},\"read\":{seen_read:?},\"namespace\":{seen_ns:?},\"name\":{seen_name:?}}}");
}
