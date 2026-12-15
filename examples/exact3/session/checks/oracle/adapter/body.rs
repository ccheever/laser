use ses_bindings as k;

struct Loan {
    t: Vec<u64>,
    data: Vec<u8>,
    dst: Vec<u8>,
}

impl Loan {
    fn new(n: usize) -> Self {
        let mut lengths = [0; 3];
        assert!(k::ses_body_storage(n.try_into().unwrap(), &mut lengths).unwrap());
        Self {
            t: vec![0; lengths[0] as usize],
            data: vec![0; lengths[1] as usize],
            dst: vec![0; lengths[2] as usize],
        }
    }

    fn result(mut self, code: i64) -> Result<Option<Body>, Error> {
        assert!(code >= 0);
        self.dst.truncate(code as u32 as usize);
        match code >> 32 {
            0 if self.dst.is_empty() => Ok(None),
            0 => Ok(Some(unpack(&mut &self.dst[..]))),
            1 => Err(Error::Invalid(String::from_utf8(self.dst).unwrap())),
            2 => Err(Error::Unsupported(match self.dst.as_slice() {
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
}

fn take<'a>(src: &mut &'a [u8], n: usize) -> &'a [u8] {
    let (a, b) = src.split_at(n);
    *src = b;
    a
}

fn size(src: &mut &[u8]) -> usize {
    u32::from_le_bytes(take(src, 4).try_into().unwrap()) as usize
}

fn string(src: &mut &[u8]) -> String {
    let n = size(src);
    String::from_utf8(take(src, n).to_vec()).unwrap()
}

// Present the K packet as the public Rust enum. Only K decodes JSON.
fn unpack(src: &mut &[u8]) -> Body {
    match take(src, 1)[0] {
        0 => Body::Scalar(Value::Null),
        1 => Body::Scalar(Value::Bool(false)),
        2 => Body::Scalar(Value::Bool(true)),
        3 => Body::Scalar(Value::String(string(src))),
        4 => Body::Number(
            string(src),
            i64::from_le_bytes(take(src, 8).try_into().unwrap()),
        ),
        5 => Body::Array((0..size(src)).map(|_| unpack(src)).collect()),
        6 => Body::Object((0..size(src)).map(|_| (string(src), unpack(src))).collect()),
        _ => unreachable!(),
    }
}

impl Body {
    pub fn parse(input: &str) -> Result<Self, Error> {
        let mut l = Loan::new(input.len());
        let code =
            k::ses_body_parse(input.as_bytes(), false, &mut l.t, &mut l.data, &mut l.dst).unwrap();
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
    let mut l = Loan::new(input.len());
    let code =
        k::ses_parse_expected(input, body.is_some(), &mut l.t, &mut l.data, &mut l.dst).unwrap();
    l.result(code).map_err(|e| e.to_string())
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
    let mut loan = Loan::new(body.len());
    let code = k::ses_matches_request(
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
    .unwrap();
    match code {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(loan.result(code).unwrap_err().to_string()),
    }
}
