use super::*;
struct Stream<'a>(&'a [u8]);
impl Stream<'_> {
    fn peek(&self) -> u8 {
        self.0.first().copied().unwrap_or(0)
    }
    fn tag(&mut self, t: u8) -> Checked<()> {
        if self.peek() != t {
            return Err(format!("unexpected slice field type, expected {t}"));
        }
        self.0 = &self.0[1..];
        Ok(())
    }
    fn buf(&mut self, t: u8) -> Checked<&[u8]> {
        self.tag(t)?;
        let n = u32::from_le_bytes(self.0[..4].try_into().unwrap()) as usize;
        let (b, tail) = self.0[4..].split_at(n);
        self.0 = tail;
        Ok(b)
    }
    fn word(&mut self, t: u8) -> Checked<String> {
        String::from_utf8(self.buf(t)?.into()).map_err(|e| e.to_string())
    }
    fn text(&mut self) -> Checked<String> {
        self.word(6)
    }
    fn boolean(&mut self) -> Checked<bool> {
        self.tag(7)?;
        let b = self.peek();
        self.tag(b)?;
        Ok(b == b't')
    }
    fn number(&mut self) -> Checked<u64> {
        let mut value = [0];
        if k::base_integer(self.buf(8)?, false, &mut value).unwrap() != 0 {
            return Err("bad unsigned integer".into());
        }
        Ok(value[0])
    }
    fn float(&mut self) -> Checked<f32> {
        if self.peek()==9 {
            self.tag(9)?;
            let (bits,tail)=self.0.split_at(4);
            self.0=tail;
            return Ok(f32::from_le_bytes(bits.try_into().unwrap()))
        }
        let mut value = [0];
        if k::base_float(self.buf(8)?, true, &mut value).unwrap() != 0 {
            return Err("bad width".into());
        }
        Ok(f32::from_bits(value[0] as u32))
    }
    fn list<T>(&mut self, mut f: impl FnMut(&mut Self) -> Checked<T>) -> Checked<Vec<T>> {
        self.tag(2)?;
        let mut list = vec![];
        while self.peek() != 4 {
            list.push(f(self)?)
        }
        self.tag(4)?;
        Ok(list)
    }
    fn pair(&mut self) -> Checked<(String, String)> {
        self.tag(2)?;
        let v = (self.text()?, self.text()?);
        self.tag(4)?;
        Ok(v)
    }
    fn event(&mut self) -> Checked<Input> {
        self.tag(3)?;
        let v = match self.word(5)?.as_str() {
            "press" => Input::Press(self.text()?),
            "text" => {
                let (a, b) = self.pair()?;
                Input::Text(a, b)
            }
            "back" => Input::Back(self.boolean()?),
            "observed" => {
                self.tag(2)?;
                let v = Input::Observed(
                    self.text()?,
                    exact_scene::Observed::named(&self.text()?).ok_or("bad observation")?,
                    exact_scene::Phase::named(&self.text()?).ok_or("bad phase")?,
                    self.text()?,
                );
                self.tag(4)?;
                v
            }
            _ => return Err("bad event".into()),
        };
        self.tag(4)?;
        Ok(v)
    }
    fn table(&mut self, mut f: impl FnMut(&str, &mut Self) -> Checked<()>) -> Checked<()> {
        self.tag(3)?;
        let mut keys = std::collections::BTreeSet::new();
        while self.peek() != 4 {
            let k = self.word(5)?;
            if !keys.insert(k.clone()) {
                return Err(format!("duplicate {k}"));
            }
            f(&k, self)?
        }
        self.tag(4)
    }
    fn reply(&mut self) -> Checked<ReplyTo> {
        let (mut to, mut status, mut body, mut failed) = (None, None, None, None);
        self.table(|k, s| {
            match k {
                "to" => to = Some(s.text()?),
                "body" => body = Some(s.text()?),
                "status" => status = Some(s.number()?.try_into().map_err(|_| "status")?),
                "failed" => failed = Some(s.text()?),
                _ => return Err(k.into()),
            }
            Ok(())
        })?;
        Ok(ReplyTo {
            to: to.ok_or("missing reply.to")?,
            status,
            body,
            failed,
        })
    }
    fn asked(&mut self) -> Checked<Asked> {
        let mut x = Asked::default();
        self.table(|k, s| {
            match k {
                "label" => x.label = s.text()?,
                "method" => x.method = s.text()?,
                "url" => x.url = s.text()?,
                "forced" => x.forced = s.boolean()?,
                "body" => x.body = Some(s.text()?),
                "turn" => x.turn = Some(s.number()?),
                _ => return Err(k.into()),
            }
            Ok(())
        })?;
        Ok(x)
    }
    fn written(&mut self) -> Checked<Written> {
        let mut x = Written::default();
        self.table(|k, s| {
            match k {
                "slot" => x.slot = s.text()?,
                "value" => x.value = s.text()?,
                "source" => x.source = Some(s.text()?),
                _ => return Err(k.into()),
            }
            Ok(())
        })?;
        Ok(x)
    }
    fn step(&mut self) -> Checked<Step> {
        self.tag(1)?;
        let mut x = Step::default();
        while self.peek() > 16 {
            let tag = self.peek();
            self.tag(tag)?;
            match tag - 16 {
                1 => x.name = self.text()?,
                2 => {
                    x.construction = Some(match self.text()?.as_str() {
                        "source" => Construction::Source,
                        "delivered" => Construction::Delivered,
                        _ => return Err("construction".into()),
                    })
                }
                3 => x.awaits_engine = self.text()?,
                4 => x.holds = self.boolean()?,
                5 => x.awaits = self.text()?,
                6 => x.fails = self.text()?,
                7 => x.open = Some(self.text()?),
                8 => x.events = self.list(Self::event)?,
                9 => x.reply = Some(self.reply()?),
                10 => x.inspect = Some(self.text()?),
                11 => x.set_token = Some(self.pair()?),
                12 => x.verdict = Some(self.text()?),
                13 => x.url = Some(self.text()?),
                14 => x.work = self.list(Self::asked)?,
                15 => x.cancelled = self.list(Self::text)?,
                16 => self.table(|id, s| {
                    x.shows.insert(id.into(), s.list(Self::text)?);
                    Ok(())
                })?,
                17 => x.writes = Some(self.list(Self::written)?),
                18 => x.reads = self.list(Self::text)?,
                19 => {
                    self.tag(2)?;
                    x.site = Some((self.text()?, self.text()?, self.list(Self::pair)?));
                    self.tag(4)?
                }
                20 => x.diff = Some(self.list(Self::text)?),
                21 => x.restored = Some(self.text()?),
                22 => x.revision = Some(self.boolean()?),
                23 => x.posted = self.boolean()?,
                24 => {
                    self.tag(2)?;
                    x.resize = Some((self.float()?, self.float()?, self.float()?));
                    self.tag(4)?
                }
                25 => x.acknowledge = self.boolean()?,
                26 => x.refuse = self.boolean()?,
                27 => x.whole = Some(self.boolean()?),
                28 => x.withhold = self.boolean()?,
                29 => x.shown = Some(self.number()?.try_into().map_err(|_| "shown")?),
                30 => x.root_width = Some(self.float()?),
                _ => return Err("field".into()),
            }
        }
        Ok(x)
    }
}
pub(super) fn parse(src: &[u8]) -> Checked<Slice> {
    let mut buf = vec![0; (src.len() * 2 + 64).min(u32::MAX as usize)];
    let mut events=vec![0; (src.len()+64).min(u32::MAX as usize)];
    let mut text=vec![0;src.len()];
    loop {
        let n = k::slice_document(src,&mut events,&mut text,&mut buf).unwrap();
        if n == -3 {
            assert!(events.len() < u32::MAX as usize, "K output exceeds one loan");
            events.resize((events.len()*2).min(u32::MAX as usize), 0);
            continue;
        }
        if n == -1 {
            assert!(buf.len() < u32::MAX as usize, "K output exceeds one loan");
            buf.resize((buf.len() * 2).min(u32::MAX as usize), 0);
            continue;
        }
        if n < 0 {
            return Err("slice.toml: invalid step or unsupported TOML syntax".into());
        }
        let mut stream = Stream(&buf[..n as usize]);
        let mut step = vec![];
        while !stream.0.is_empty() {
            step.push(stream.step()?)
        }
        return Ok(Slice { step });
    }
}
