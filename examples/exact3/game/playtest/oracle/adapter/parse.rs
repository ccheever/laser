pub(super) struct Parser {
    t: Vec<u64>,
    text: Vec<u8>,
}
impl Parser {
    pub(super) fn parse(line: &str) -> Result<Parser, PlaytestError> {
        let mut tape = vec![0; 1 + 2 * line.len()];
        let mut text = vec![0; line.len()];
        let code = pt::pt_parse(line.as_bytes(), &mut tape, &mut text).unwrap();
        let start = tape[0] as u32 as usize;
        let end = (tape[0] >> 32) as usize;
        if code == 0 {
            return Ok(Parser { t: tape, text });
        }
        let detail = if matches!(code, 19 | 21) {
            &line[start..end]
        } else {
            ""
        };
        Err(bad(code, detail, start as u64))
    }
}
fn bad(code: u32, arg: &str, pos: u64) -> PlaytestError {
    let mut dst = vec![0; arg.len() + 96];
    let n = pt::pt_bad(code, arg.as_bytes(), pos, &mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    Bad(String::from_utf8(dst).unwrap())
}
impl Parser {
    pub fn root(&self) -> Json<'_> {
        Json {
            t: &self.t,
            s: &self.text,
            p: 1,
        }
    }
}
use PlaytestError::InvalidJson as Bad;
type Read<T> = Result<T, PlaytestError>;
#[derive(Clone, Copy)]
pub(super) struct Json<'a> {
    pub t: &'a [u64],
    pub s: &'a [u8],
    pub p: u32,
}
impl<'a> Json<'a> {
    fn at(self, p: u32) -> Self {
        Self { p, ..self }
    }
    pub fn get(self, key: &str) -> Option<Self> {
        let p = pt::pt_find(self.t, self.s, self.p, key.as_bytes()).unwrap();
        (p != 0).then(|| self.at(p))
    }
    pub fn text(self, x: u64) -> &'a str {
        std::str::from_utf8(&self.s[x as u32 as usize..(x >> 32) as usize]).unwrap()
    }
    fn read(self, kind: u32) -> Option<u64> {
        let mut v = [0];
        pt::pt_read(self.t, self.p, kind, &mut v).unwrap().then_some(v[0])
    }
    pub fn is_null(self) -> bool {
        self.read(0).is_some()
    }
    pub fn as_obj(self) -> Read<Self> {
        self.read(6).map(|_| self).ok_or_else(|| bad(31, "", 0))
    }
    pub fn as_str(self, k: &str) -> Read<&'a str> {
        self.read(4).map(|x| self.text(x)).ok_or_else(|| bad(61, k, 0))
    }
    pub fn as_u64(self, k: &str) -> Read<u64> {
        self.read(7).ok_or_else(|| bad(62, k, 0))
    }
    pub fn as_bool(self, k: &str) -> Read<bool> {
        self.read(1).map(|n| n != 0).ok_or_else(|| bad(63, k, 0))
    }
    pub fn as_arr(self, k: &str) -> Read<Vec<Self>> {
        let n = pt::pt_children(self.t, self.p, &mut []).unwrap();
        if n == u32::MAX {
            return Err(bad(64, k, 0));
        }
        let mut indices = vec![0; n as usize];
        pt::pt_children(self.t, self.p, &mut indices).unwrap();
        Ok(indices.into_iter().map(|p| self.at(p)).collect())
    }
    fn mask(self, x: u64) -> Read<ObserveMask> {
        let code = x as u32;
        if code < 128 {
            return Ok(ObserveMask(code));
        }
        let arg = if code == 130 {
            self.at((x >> 32) as u32).as_str("")?
        } else {
            ""
        };
        Err(bad(code, arg, 0))
    }
}
pub(super) fn req<'a>(obj: Json<'a>, k: &str) -> Read<Json<'a>> {
    obj.get(k).ok_or_else(|| bad(65, k, 0))
}
pub(super) fn opt_u64(obj: Json, k: &str, default: u64) -> Read<u64> {
    let mut d = [0];
    pt::pt_uint(obj.t, obj.s, obj.p, k.as_bytes(), default, &mut d)
        .unwrap()
        .then_some(d[0])
        .ok_or_else(|| bad(62, k, 0))
}
pub(super) fn parse_inline_observe_spec(v: Json) -> Read<Option<(ObserveMask, ViewId)>> {
    let mut dst = [0; 2];
    match pt::pt_inline(v.t, v.s, v.p, &mut dst).unwrap() {
        0 => Ok(None),
        1 | 2 => Ok(Some((v.mask(dst[0])?, ViewId(dst[1] as u32)))),
        _ => Err(bad(66, "", 0)),
    }
}
pub(super) fn parse_mask(v: Json) -> Read<ObserveMask> {
    let p = v.get("mask").map_or(0, |x| x.p);
    v.mask(pt::pt_mask(v.t, v.s, p).unwrap())
}
pub(super) fn parse_filter(v: Json) -> Read<LookFilter> {
    let mut d = [0; 4];
    let p = v.get("filter").map_or(0, |x| x.p);
    Err(match pt::pt_filter_args(v.t, v.s, p, &mut d).unwrap() {
        0 => {
            return Ok(LookFilter {
                owner: (d[0] & 1 != 0).then_some(Owner::Entity(Entity {
                    index: d[1] as u32,
                    generation: d[2] as u32,
                })),
                overlay_only: d[0] & 2 != 0,
                max_entries: (d[0] & 4 != 0).then_some(d[3] as usize),
            })
        }
        n => bad(50 + n, "", 0),
    })
}
pub(super) fn parse_stop(v: Json) -> Read<StopOn> {
    let mut d = [0; 5];
    let code = pt::pt_predicate(v.t, v.s, v.p, &mut d).unwrap();
    if code != 0 {
        return Err(bad(30 + code, if code == 10 { v.text(d[2]) } else { "" }, 0));
    }
    let x = d[1];
    Ok(match d[0] {
        0 => StopOn::Ticks(x),
        1 => StopOn::Event(v.text(x).into()),
        2 => StopOn::PausedIs(x != 0),
        3 => StopOn::FactChanged(v.text(x).into()),
        4 => StopOn::FactThreshold {
            key: v.text(x).into(),
            cmp: [Cmp::Lt, Cmp::Le, Cmp::Eq, Cmp::Ne, Cmp::Ge, Cmp::Gt][d[2] as usize],
            value: if d[3] == 1 {
                FactValue::Int(d[4] as i64)
            } else {
                FactValue::Milli(d[4] as i64)
            },
        },
        _ => StopOn::Any(
            v.at(x as u32)
                .as_arr("any")?
                .into_iter()
                .map(parse_stop)
                .collect::<Read<_>>()?,
        ),
    })
}

pub(super) fn hex_decode(s: &str) -> Read<Vec<u8>> {
    let mut dst = vec![0; s.len() / 2];
    let n = pt::pt_unhex(s.as_bytes(), &mut dst).unwrap();
    if n < 0 {
        return Err(bad(70 + (-n) as u32, "", 0));
    }
    dst.truncate(n as usize);
    Ok(dst)
}
