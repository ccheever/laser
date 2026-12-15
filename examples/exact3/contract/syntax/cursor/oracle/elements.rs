    fn at_continuation(&self) -> bool {
        let (tokens, text) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let r = syntax_ffi::cs_p_element_next(
            2, self.pos.try_into().unwrap(), tokens, text, &mut [0; 2], &mut [],
        ).unwrap();
        assert!(r.status <= 1);
        r.status == 1
    }

    #[inline(never)]
    fn element_next(&mut self, continued: bool) -> R<(u32, String, Span)> {
        let (tokens, text) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let mut state = [0; 2];
        let mut bytes = vec![0; 64];
        loop {
            let r = syntax_ffi::cs_p_element_next(
                continued as u32, self.pos.try_into().unwrap(), tokens, text, &mut state, &mut bytes,
            ).unwrap();
            if r.status == u32::MAX {
                assert!(bytes.len() < 1024 + text.len());
                bytes.resize(bytes.len() * 2, 0);
                continue;
            }
            bytes.truncate(r.value as usize);
            let name = String::from_utf8(bytes).unwrap();
            let span = Span { end_col: state[1], ..self.tokens[self.pos].span };
            self.pos = state[0] as usize;
            if r.status == 4 {
                return Err(SyntaxError { id: "syntax-expected-attr", message: name, span });
            }
            return Ok((r.status, name, span));
        }
    }

    fn attr_line(
        &mut self,
        positional: &mut Vec<Expr>,
        attrs: &mut Vec<Attr>,
        continuation: bool,
        element: Option<(&str, Span)>,
    ) -> R<()> {
        let mut ranges = vec![];
        let mut names = vec![];
        let retain = |name: &str, ranges: &mut Vec<u32>, names: &mut Vec<u8>| {
            ranges.push(names.len().try_into().unwrap());
            names.extend_from_slice(name.as_bytes());
            ranges.push(names.len().try_into().unwrap());
        };
        for attr in attrs.iter() { retain(&attr.name, &mut ranges, &mut names); }
        loop {
            let (kind, raw, span) = self.element_next(continuation)?;
            let start = self.pos;
            if kind == 3 { return Ok(()); }
            if kind == 0 {
                let value = self.expr().map_err(|error| {
                    self.view_write_error(error, element, start, positional.is_empty())
                })?;
                positional.push(value);
                continue;
            }
            let bare = kind == 2;
            let value = if bare {
                Expr::Bool(true, span)
            } else {
                let value = self.attr_value().map_err(|error| {
                    self.view_write_error(error, element, start, attrs.is_empty())
                })?;
                self.apply_physical_unit(value)?
            };
            let quoted = matches!(value, Expr::Str(..) | Expr::Template(..));
            let mut bytes = vec![0; raw.len() + 80];
            let r = syntax_ffi::cs_p_element_name(
                raw.as_bytes(), quoted as u32, bare as u32, &ranges, &names, &mut bytes,
            ).unwrap();
            assert!(r.status < 4);
            bytes.truncate(r.value as usize);
            let name = String::from_utf8(bytes).unwrap();
            if r.status & 1 != 0 {
                self.margin_ranges.push((span, self.tokens[start].span, self.tokens[self.pos - 1].span));
            }
            if !bare {
                self.unquoted_unit(&raw, &value)?;
                self.record_extent(span);
            }
            if r.status & 2 != 0 {
                return Err(SyntaxError {
                    id: "syntax-duplicate-attr", message: name,
                    span: if bare { self.peek().span } else { span },
                });
            }
            retain(&name, &mut ranges, &mut names);
            attrs.push(Attr { name, value, span, written: true });
        }
    }
