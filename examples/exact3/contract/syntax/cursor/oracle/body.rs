    pub(super) fn block_or_brace<T>(&mut self, item: impl FnMut(&mut Self) -> R<T>) -> R<Vec<T>> {
        self.run_body(None, "", item)
    }

    pub(super) fn required_block_or_brace<T>(
        &mut self,
        span: Span,
        construct: &str,
        item: impl FnMut(&mut Self) -> R<T>,
    ) -> R<Vec<T>> {
        self.run_body(Some(span), construct, item)
    }

    #[inline(never)]
    fn body_request(&mut self, child: u32, at: Option<Span>, construct: &str,
                    state: &mut [u32; 7], handles: &mut [u32]) -> R<u32> {
        let (tokens, text) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let seq = self.cst.as_ref().map_or(u32::MAX, |sink| sink.events.len().try_into().unwrap());
        let mut events = [0; 8];
        let mut message = Vec::new();
        let mut request = |out: &mut [u8]| syntax_ffi::cs_p_body_step(
            self.pos.try_into().unwrap(), child, seq, at.is_some().into(), tokens, text,
            construct.as_bytes(), state, handles, &mut events, out,
        ).unwrap();
        let mut step = request(&mut message);
        if step.status == u32::MAX {
            message.resize(512 + text.len() + construct.len(), 0);
            step = request(&mut message);
        }
        assert_ne!(step.status, u32::MAX);
        self.pos = state[5] as usize;
        if let Some(sink) = &mut self.cst {
            for event in events.chunks_exact(4).take(state[6] as usize) {
                sink.events.push(CstEvent {
                    start_raw: event[0],
                    end_raw: event[1],
                    kind: crate::cst_build::kind(event[2]),
                    seq: event[3],
                });
            }
        }
        let (id, span) = match step.status {
            0..=2 => return Ok(step.status),
            11 => ("syntax-expected-newline", self.peek().span),
            12 => ("syntax-legacy-brace-block", self.peek().span),
            13 => ("syntax-empty-block", at.unwrap()),
            _ => panic!("invalid body status"),
        };
        message.truncate(step.value as usize);
        Err(SyntaxError { id, span, message: String::from_utf8(message).unwrap() })
    }

    fn run_body<T>(&mut self, at: Option<Span>, construct: &str,
                   mut item: impl FnMut(&mut Self) -> R<T>) -> R<Vec<T>> {
        let mut state = [0; 7];
        let mut pending: Vec<Option<T>> = Vec::new();
        let mut handles = Vec::new();
        let mut child = u32::MAX;
        loop {
            let op = self.body_request(child, at, construct, &mut state, &mut handles)?;
            let value = match op {
                0 => return Ok(handles[..state[1] as usize].iter()
                    .map(|&id| pending[id as usize].take().unwrap()).collect()),
                1 => item(self)?,
                2 => self.discarding(&mut item)?,
                _ => unreachable!(),
            };
            child = pending.len().try_into().unwrap();
            pending.push(Some(value));
            handles.push(0);
        }
    }
