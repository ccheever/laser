struct Rows<'a>(&'a [u8]);

impl<'a> Rows<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let (prefix, tail) = self.0.split_at(n);
        self.0 = tail;
        prefix
    }

    fn word(&mut self) -> u32 {
        u32::from_le_bytes(self.take(4).try_into().unwrap())
    }

    fn pos(&mut self) -> Pos {
        Pos {
            line: self.word(),
            col: self.word(),
        }
    }

    fn field(&mut self) -> String {
        let len = self.0.iter().position(|&b| b == 0).unwrap();
        let bytes = self.take(len + 1);
        std::str::from_utf8(&bytes[..len]).unwrap().into()
    }
}

const WINDOW: usize = u32::MAX as usize;

fn initial(bytes: usize) -> usize {
    bytes.saturating_mul(8).saturating_add(128).min(WINDOW)
}

fn larger(len: usize) -> Option<usize> {
    (len < WINDOW).then(|| len.saturating_mul(2).min(WINDOW))
}

// K returns -4 for insufficient lookahead. Neither retry commits its
// cursor. The host only loans slices, relocates spans and decodes rows.
const PAGE: usize = 65536;

fn scan(text: &str, faults: &mut Vec<(Pos, Fault)>, seeds: Seeds, goal: usize) -> Option<Vec<Token>> {
    let mut tokens = vec![];
    let mut cursor = st_k::StLexCursor { line: 1, col: 1, ..Default::default() };
    let mut base = 0;
    let ignore = seeds.has(Seed::NulIgnored);
    let unbounded = seeds.has(Seed::WordsUnbounded);
    loop {
        let remaining = &text[base..];
        let mut width = goal.saturating_mul(2).clamp(8, WINDOW);
        let mut size = initial(remaining.len().min(goal));
        let mut buf;
        let next = loop {
            let mut len = width.min(remaining.len());
            while !remaining.is_char_boundary(len) { len -= 1; }
            buf = vec![0; size];
            let input = &remaining.as_bytes()[..len];
            let single = text.len() <= goal;
            let n = if single {
                st_k::st_lex(input, ignore, unbounded, &mut buf)
            } else {
                st_k::st_lex_page(input, ignore, unbounded, len < remaining.len(),
                                  goal as u32, &mut cursor, &mut buf)
            }.ok()?;
            match n {
                -4 if len < remaining.len() => width = larger(width)?,
                -1 => size = larger(size)?,
                _ => {
                    let used = usize::try_from(n).ok()?;
                    if used > size { return None; }
                    buf.truncate(used);
                    if single { break text.len(); }
                    let taken = cursor.taken as usize;
                    if taken == 0 || taken > len { return None; }
                    break base + taken;
                }
            }
        };
        decode(&buf, text, base, next == text.len(), &mut tokens, faults);
        if next == text.len() { return Some(tokens); }
        base = next;
    }
}

pub fn lex(text: &str, faults: &mut Vec<(Pos, Fault)>, seeds: Seeds) -> Vec<Token> {
    let before = faults.len();
    if let Some(tokens) = scan(text, faults, seeds, PAGE) { return tokens; }
    faults.truncate(before);
    let at = Pos { line: 1, col: 1 };
    faults.push((at, Fault::syntax("an unavailable lexer result", "check the input size and available memory")));
    vec![Token { at, tok: Tok::End, span: (0,0) }]
}

fn decode(buf: &[u8], text: &str, base: usize, last: bool, tokens: &mut Vec<Token>,
          faults: &mut Vec<(Pos, Fault)>) {
    let mut data = Rows(buf);
    loop {
        let tag = data.take(1)[0];
        let at = data.pos();
        let span = (base + data.word() as usize, base + data.word() as usize);
        let tok = match tag {
            1 => Tok::Word(text[span.0..span.1].into()),
            2 => {
                let len = data.word() as usize;
                Tok::Str(std::str::from_utf8(data.take(len)).unwrap().into())
            }
            3 => Tok::Nl,
            4 => Tok::Indent,
            5 => Tok::Dedent,
            6 if !last => break,
            6 => Tok::End,
            c => Tok::Punct(c as char),
        };
        tokens.push(Token { tok, at, span });
        if tag == 6 {
            break;
        }
    }
    while !data.0.is_empty() {
        let at = data.pos();
        let message = data.field();
        let expected = data.field();
        let fix = data.field();
        faults.push((at, Fault::new("K-syntax", message, fix).expected(expected)));
    }
}
