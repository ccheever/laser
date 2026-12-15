use crate::{ffi::*, PathPrefix};
pub const SPAWN: &str = "process.spawn";
pub const LOGIN: &str = "login:";
pub const HOLD: &str = "secret.hold";
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpawnTarget {
    Name(String),
    Path(PathPrefix),
}
fn message(s: &str, code: u32) -> String {
    let mut buf = vec![0; s.len() + 256];
    let n = gr_process_message(s.as_bytes(), code, &mut buf).unwrap();
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}
impl SpawnTarget {
    pub fn parse(s: &str) -> Result<Self, String> {
        let mut buf = vec![0; s.len()];
        let code = gr_spawn(s.as_bytes(), &mut buf).unwrap();
        if code != 0 {
            return Err(message(s, code));
        }
        Ok(if let Some(n) = s.strip_prefix("path:") {
            Self::Name(n.into())
        } else {
            Self::Path(PathPrefix::new(s).unwrap())
        })
    }
    pub fn admits(&self, program: &str) -> bool {
        let text = match self {
            Self::Name(n) => format!("path:{n}"),
            Self::Path(p) => p.to_string(),
        };
        let s = if text.starts_with('"') {
            serde_json::from_str(&text).unwrap()
        } else {
            text
        };
        gr_admits(
            s.as_bytes(),
            program.as_bytes(),
            &mut vec![0; s.len()],
            &mut vec![0; program.len()],
        )
        .unwrap()
    }
}
pub fn is_process_line(s: &str) -> bool {
    gr_process_line(s.as_bytes()).unwrap()
}
pub fn validate(s: &str) -> Result<(), String> {
    let c = gr_validate(s.as_bytes(), &mut vec![0; s.len()]).unwrap();
    if c == 0 {
        Ok(())
    } else {
        Err(message(
            if c == 1 {
                s
            } else {
                s.split_whitespace().nth(1).unwrap()
            },
            c,
        ))
    }
}
fn query<'a>(s: &'a str, p: &str, mode: u32, i: u32) -> Option<&'a str> {
    let v = gr_process(
        s.as_bytes(),
        p.as_bytes(),
        mode,
        i,
        &mut vec![0; s.len()],
        &mut vec![0; p.len()],
    )
    .unwrap();
    let start = (v >> 32) as usize;
    (v != 0).then(|| &s[start..start + v as u32 as usize])
}
pub fn admitting<'a>(s: &'a str, p: &str) -> Option<&'a str> {
    query(s, p, 0, 0)
}
pub fn spawns(s: &str) -> bool {
    query(s, "", 1, 0).is_some()
}
pub fn login_variables(s: &str) -> Vec<&str> {
    (0..).map_while(|i| query(s, "", 2, i)).collect()
}
pub fn held_secrets(s: &str) -> Vec<&str> {
    (0..).map_while(|i| query(s, "", 3, i)).collect()
}
pub fn named_twice(s: &str) -> Option<String> {
    query(s, "", 4, 0).map(|n| message(n, 9))
}
