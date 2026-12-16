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

fn tape(text: &str, seeds: Seeds) -> Option<Vec<u8>> {
    let mut size = initial(text.len());
    loop {
        // A short write has no usable prefix. A fresh zeroed allocation
        // avoids copying or touching an entire discarded multi-GiB window.
        let mut buf = vec![0; size];
        let n = st_k::st_lex(
            text.as_bytes(),
            seeds.has(Seed::NulIgnored),
            seeds.has(Seed::WordsUnbounded),
            &mut buf,
        ).ok()?;
        if n == -1 {
            size = larger(size)?;
            continue;
        }
        let used = usize::try_from(n).ok()?;
        if used > size { return None; }
        buf.truncate(used);
        return Some(buf);
    }
}

pub fn lex(text: &str, faults: &mut Vec<(Pos, Fault)>, seeds: Seeds) -> Vec<Token> {
    let Some(buf) = tape(text, seeds) else {
        let at = Pos { line: 1, col: 1 };
        faults.push((at, Fault::syntax("an unavailable lexer result", "check the input size and available memory")));
        return vec![Token { at, tok: Tok::End, span: (0,0) }];
    };
    let mut data = Rows(&buf);
    let mut tokens = vec![];
    loop {
        let tag = data.take(1)[0];
        let at = data.pos();
        let span = (data.word() as usize, data.word() as usize);
        let tok = match tag {
            1 => Tok::Word(text[span.0..span.1].into()),
            2 => {
                let len = data.word() as usize;
                Tok::Str(std::str::from_utf8(data.take(len)).unwrap().into())
            }
            3 => Tok::Nl,
            4 => Tok::Indent,
            5 => Tok::Dedent,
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
    tokens
}
