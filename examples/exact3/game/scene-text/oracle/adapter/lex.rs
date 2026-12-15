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

pub fn lex(text: &str, faults: &mut Vec<(Pos, Fault)>, seeds: Seeds) -> Vec<Token> {
    let mut buf = vec![0; 128 + text.len() * 8];
    let mut data = loop {
        let n = st_k::st_lex(
            text.as_bytes(),
            seeds.has(Seed::NulIgnored),
            seeds.has(Seed::WordsUnbounded),
            &mut buf,
        )
        .unwrap();
        if n != -1 {
            break Rows(&buf[..usize::try_from(n).unwrap()]);
        }
        buf.resize(buf.len() * 2, 0);
    };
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
