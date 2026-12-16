impl Packet {
    pub fn record(&mut self, op: u32, answer: Result<Vec<u8>, LowerError>) {
        use std::{fmt::Write as _, io::Write as _};
        self.close(0);
        let mut bytes = match answer {
            Ok(data) => data,
            Err(e) => {
                let mut bytes = vec![255];
                let pos = self
                    .spans
                    .iter()
                    .find(|(i, s)| (*i == 0 || *i >= self.blame_from) && *s == e.span)
                    .unwrap()
                    .0;
                bytes.extend(u32::try_from(pos).unwrap().to_le_bytes());
                bytes.extend(e.id.as_bytes());
                bytes.push(0);
                bytes.extend(e.message.as_bytes());
                bytes
            }
        };
        let mut row = format!("{op}\t");
        for b in &self.data {
            write!(row, "{b:02x}").unwrap()
        }
        row.push('\t');
        for b in bytes.drain(..) {
            write!(row, "{b:02x}").unwrap()
        }
        row.push('\n');
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(std::env::var("CL_TRACE").unwrap())
            .unwrap()
            .write_all(row.as_bytes())
            .unwrap();
    }
}
pub fn expression(b: &mut Vec<u8>, e: &Expr) {
    match e {
        Expr::Str(s, _) => b.push(
            [1u8, 2, 3, 8, 10, 11]
                .into_iter()
                .find(|&c| font_word(c) == s)
                .unwrap(),
        ),
        Expr::Bool(x, _) => b.push(if *x { 12 } else { 0 }),
        Expr::None(_) => b.push(6),
        Expr::Ternary(c, a, d, _) => {
            b.push(4);
            expression(b, a);
            expression(b, d)
        }
        Expr::Match { some, none, .. } => {
            b.push(7);
            expression(b, some);
            expression(b, none)
        }
        Expr::Let { body, .. } => {
            b.push(5);
            expression(b, body)
        }
        _ => unreachable!(),
    }
}
pub fn canonical(e: &Expr, b: &mut Vec<u8>) {
    match e {
        Expr::Str(s, _) => {
            b.push(1);
            b.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
            b.extend(s.as_bytes())
        }
        Expr::Ternary(_, a, c, _) => {
            b.push(4);
            canonical(a, b);
            canonical(c, b)
        }
        Expr::Let { body, .. } => {
            b.push(5);
            canonical(body, b)
        }
        _ => unreachable!(),
    }
}
pub fn descriptor(t: &crate::tags::Tag) -> Vec<u8> {
    let mut b = vec![t.node_type as u8];
    b.extend(t.positional.map_or(u16::MAX, |id| id as u16).to_le_bytes());
    b.push(u8::try_from(t.fixed_styles.len()).unwrap());
    b.push(u8::try_from(t.fixed_props.len()).unwrap());
    for &(id, s) in t.fixed_styles {
        b.push(id as u8);
        b.push(u8::try_from(s.len()).unwrap());
        b.extend(s.as_bytes())
    }
    for &(id, s) in t.fixed_props {
        b.extend((id as u16).to_le_bytes());
        b.push(u8::try_from(s.len()).unwrap());
        b.extend(s.as_bytes())
    }
    b
}

fn private_loan(_: u32, _: &str) -> Option<Vec<u8>> { None }
