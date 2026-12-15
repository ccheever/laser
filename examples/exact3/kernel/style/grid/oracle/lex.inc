use cssparser::{ParseError, Parser, ParserInput, Token};
#[derive(Default)]
struct Input {
    tokens: Vec<u64>,
    data: Vec<String>,
}
impl Input {
    fn add(&mut self, t: u32, bits: u32, data: String) {
        self.tokens.push(t as u64 | ((bits as u64) << 32));
        self.data.push(data);
    }
    fn scan<'i>(
        &mut self,
        p: &mut Parser<'i, '_>,
        depth: usize,
        classify: &dyn Fn(u32, &str) -> u32,
    ) -> Result<(), ParseError<'i, ()>> {
        while !p.is_exhausted() {
            let at = p.position();
            let t = p.next()?.clone();
            let mut data = String::new();
            let mut bits = 0;
            let mut tag = match &t {
                Token::Ident(name) => {
                    data = name.to_string();
                    classify(0, name)
                }
                Token::Dimension { value, unit, .. } => {
                    bits = value.to_bits();
                    classify(2, unit)
                }
                Token::Number {
                    value, int_value, ..
                } => {
                    bits = value.to_bits();
                    if let Some(v) = int_value {
                        let count = (*v).clamp(0, 65536) as u32;
                        17 | (count << 8)
                    } else {
                        16
                    }
                }
                Token::Percentage { unit_value, .. } => {
                    bits = unit_value.to_bits();
                    18
                }
                Token::Function(name) => classify(1, name),
                Token::SquareBracketBlock => 19,
                Token::Comma => 21,
                _ => 0,
            };
            if tag == 12 {
                p.parse_nested_block(|p| {
                    while p.next_including_whitespace_and_comments().is_ok() {}
                    Ok::<_, ParseError<()>>(())
                })?;
                data = p.slice_from(at).to_string()
            } else if tag == 15 {
                data = format!("calc({})", p.slice_from(at).trim())
            } else if matches!(t, Token::SquareBracketBlock | Token::Function(_)) {
                self.add(tag, 0, String::new());
                // A template permits at most repeat, then one track
                // function or a name block. Beyond that no token fits.
                if depth >= 2 {
                    return Err(p.new_custom_error(()));
                }
                p.parse_nested_block(|p| self.scan(p, depth + 1, classify))?;
                tag = 20
            }
            self.add(tag, bits, data);
        }
        Ok(())
    }
    fn read(s: &str, classify: &dyn Fn(u32, &str) -> u32) -> Self {
        let mut src = ParserInput::new(s);
        let mut input = Self::default();
        if input.scan(&mut Parser::new(&mut src), 0, classify).is_err() {
            input.add(0, 0, String::new());
        }
        input
    }
}
