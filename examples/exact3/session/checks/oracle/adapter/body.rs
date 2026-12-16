use ses_bindings as k;

struct Loan {
    t: Vec<u64>,
    data: Vec<u8>,
    dst: Vec<u8>,
}

impl Loan {
    fn run(n: usize, mut call: impl FnMut(&mut Self) -> i64) -> (Self, i64) {
        let mut limits = [0; 3];
        assert!(k::ses_body_storage(n.try_into().unwrap(), &mut limits).unwrap());
        let mut loan = Self {
            t: vec![0; limits[0].min(1024) as usize],
            data: vec![0; limits[1] as usize],
            dst: vec![0; limits[2].min(1024) as usize],
        };
        loop {
            let code = call(&mut loan);
            if code != -1 {
                return (loan, code);
            }
            let words = k::ses_checks_grow(loan.t.len() as u32, limits[0]).unwrap();
            let bytes = k::ses_checks_grow(loan.dst.len() as u32, limits[2]).unwrap();
            assert!(
                words != 0 || bytes != 0,
                "document exceeds the K tape or packet"
            );
            if words != 0 {
                loan.t.resize(words as usize, 0);
            }
            if bytes != 0 {
                loan.dst.resize(bytes as usize, 0);
            }
        }
    }

    fn error(&self, code: i64) -> (u32, Vec<u8>) {
        let mut bytes = vec![0; code as u32 as usize];
        let mut stored = k::SesBodyError::default();
        assert!(k::ses_checks_error(code, &self.dst, &mut bytes, &mut stored).unwrap());
        assert_eq!(stored.error.message, 1);
        bytes.truncate(stored.size as usize);
        (stored.error.tag, bytes)
    }

    fn result(self, code: i64) -> Result<Option<Body>, Error> {
        assert!(code >= 0);
        if code == 0 {
            return Ok(None);
        }
        if code >> 32 == 0 {
            return Ok(Some(self.node(7).1));
        }
        let (tag, bytes) = self.error(code);
        match tag {
            1 => Err(Error::Invalid(String::from_utf8(bytes).unwrap())),
            2 => Err(Error::Unsupported(match bytes.as_slice() {
                b"the request check supports JSON nested up to 128 levels" => {
                    "the request check supports JSON nested up to 128 levels"
                }
                b"the request check cannot represent this JSON exponent" => {
                    "the request check cannot represent this JSON exponent"
                }
                _ => unreachable!(),
            })),
            _ => unreachable!(),
        }
    }

    fn text(&self, first: u64, count: u64) -> String {
        String::from_utf8(self.data[first as usize..(first + count) as usize].to_vec()).unwrap()
    }

    // Rust enum projection only. The tape determines child order and key identity.
    fn node(&self, pos: u64) -> (u64, Body, u64) {
        let mut row = k::SesBody::default();
        let mut links = [0; 2];
        assert!(k::ses_checks_node(&self.t, &self.data, pos, &mut row, &mut links).unwrap());
        let [key, next] = links;
        let k::SesBody { tag, first, count, scale } = row;
        let (first, count) = (u64::from(first), u64::from(count));
        let mut child = first;
        let members = (0..count).map(|_| {
            let (key, value, next) = self.node(child);
            child = next;
            (key, value)
        });
        let value = match tag {
            0 => Body::Scalar(Value::Null),
            1 => Body::Scalar(Value::Bool(false)),
            2 => Body::Scalar(Value::Bool(true)),
            3 => Body::Scalar(Value::String(self.text(first, count))),
            4 => Body::Number(self.text(first, count), scale),
            5 => Body::Array(members.map(|(_, value)| value).collect()),
            6 => Body::Object(
                members
                    .map(|(k, value)| (self.text(k >> 32, k as u32 as u64), value))
                    .collect(),
            ),
            _ => unreachable!(),
        };
        (key, value, next)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (tag, text) = match self {
            Self::Invalid(s) => (1, s.as_bytes()),
            Self::Unsupported(s) => (2, s.as_bytes()),
        };
        // Public constructors can supply an arbitrary message. Lend UTF-8
        // windows without splitting a scalar at the ABI length boundary.
        let mut tail = std::str::from_utf8(text).unwrap();
        loop {
            let n = tail.floor_char_boundary(65536);
            let (part, rest) = tail.split_at(n);
            let mut dst = vec![0; n];
            let wrote = k::ses_checks_display(tag, part.as_bytes(), &mut dst).unwrap();
            assert_eq!(wrote, n as i64);
            f.write_str(std::str::from_utf8(&dst).unwrap())?;
            if rest.is_empty() {
                return Ok(());
            }
            tail = rest;
        }
    }
}

impl Body {
    pub fn parse(input: &str) -> Result<Self, Error> {
        let (l, code) = Loan::run(input.len(), |l| {
            k::ses_body_parse(input.as_bytes(), false, &mut l.t, &mut l.data, &mut l.dst).unwrap()
        });
        l.result(code).map(Option::unwrap)
    }
}

impl PartialEq for Body {
    fn eq(&self, other: &Self) -> bool {
        let (mut a, mut b) = (vec![], vec![]);
        packet::pack(self, &mut a);
        packet::pack(other, &mut b);
        k::ses_body_equal(&a, &b).unwrap()
    }
}

pub fn parse_expected(body: Option<&str>) -> Result<Option<Body>, String> {
    let input = body.unwrap_or_default().as_bytes();
    let (l, code) = Loan::run(input.len(), |l| {
        k::ses_parse_expected(input, body.is_some(), &mut l.t, &mut l.data, &mut l.dst).unwrap()
    });
    if code >= 1 << 32 {
        // Expected-body diagnostics include a prefix even for unsupported
        // values, so their public representation is an owned String.
        let (_, bytes) = l.error(code);
        return Err(String::from_utf8(bytes).unwrap());
    }
    Ok(l.result(code).unwrap())
}

pub fn matches_request(
    expected_method: &str,
    expected_url: &str,
    expected_body: Option<&Body>,
    issued: &[(String, String, Vec<u8>)],
) -> Result<bool, String> {
    let mut packet = vec![];
    if let Some(value) = expected_body {
        packet::pack(value, &mut packet);
    }
    let (method, url, body) = issued
        .first()
        .map(|(m, u, b)| (m.as_bytes(), u.as_bytes(), b.as_slice()))
        .unwrap_or_default();
    let (loan, code) = Loan::run(body.len(), |loan| {
        k::ses_matches_request(
            expected_method.as_bytes(),
            expected_url.as_bytes(),
            &packet,
            issued.len() as u64,
            method,
            url,
            body,
            &mut loan.t,
            &mut loan.data,
            &mut loan.dst,
        )
        .unwrap()
    });
    match code {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(loan.result(code).unwrap_err().to_string()),
    }
}
