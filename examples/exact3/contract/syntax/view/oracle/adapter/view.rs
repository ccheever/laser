impl Parser<'_> {
    pub(super) fn view_block(&mut self) -> R<Vec<Node>> {
        self.loan_view(16)
    }
    pub(super) fn view_rest(&mut self) -> R<Vec<Node>> {
        self.loan_view(17)
    }
    fn loan_view(&mut self, op: u32) -> R<Vec<Node>> {
        let mut l = Loan::new(self)?;
        let mut nodes = vec![];
        loop {
            let (s, k) = l.step(self, op)?;
            match s {
                0 => return Ok(nodes),
                114 => self.node(&mut nodes)?,
                115 => self.skip_slashdash_node(false)?,
                116 => self.view_rest_let(&mut nodes)?,
                _ => return Err(l.error(self, s, k, &[], None)),
            }
        }
    }
    fn put_extent(&mut self, span: Span, at: u32) {
        self.names
            .extents
            .insert(span, self.tokens.get(at as usize).map_or(span, |t| t.span));
    }
    #[inline(never)]
    pub(super) fn node_use(&mut self, word: String, span: Span, out: &mut Vec<Node>) -> R<()> {
        let mut l = Loan::new(self)?;
        let mut args = vec![];
        let mut children = vec![];
        loop {
            let (s, k) = l.step(self, 18)?;
            match s {
                0 => {
                    self.put_extent(span, k);
                    out.push(Node::Use {
                        name: word,
                        args,
                        children,
                        span,
                    });
                    return Ok(());
                }
                117 => args = self.parse_component_call_args()?,
                110 => children = self.view_block()?,
                _ => return Err(l.error(self, s, k, &[], None)),
            }
        }
    }
    #[inline(never)]
    pub(super) fn node_element(&mut self, word: String, span: Span, out: &mut Vec<Node>) -> R<()> {
        let mut l = Loan::new(self)?;
        let mut positional = vec![];
        let mut attrs = vec![];
        let mut children = vec![];
        loop {
            let (s, k) = l.step(self, 19)?;
            match s {
                0 => {
                    return self.finalize_element(
                        word,
                        k != 0,
                        span,
                        positional,
                        attrs,
                        &mut children,
                        out,
                    );
                }
                118 => {
                    let h = self.eat_tag_hash_id(span, &mut attrs)?;
                    l.f[7] = h.line;
                    l.f[8] = h.end_col;
                }
                112 => self.parse_paren_element_args(&word, &mut positional, &mut attrs)?,
                119 | 104 => {
                    self.attr_line(&mut positional, &mut attrs, s == 104, Some((&word, span)))?
                }
                105 => self.state_part(&l.output(), false, &mut attrs)?,
                120 => self.part(&l.output(), false, &mut attrs)?,
                111 => children = self.view_rest()?,
                _ => return Err(l.error(self, s, k, &[], None)),
            }
        }
    }
    pub(super) fn case_end(&mut self, var: Option<&str>, what: &str) -> R<()> {
        let mut l = Loan::new(self)?;
        l.context = what.into();
        l.key(var.unwrap_or_default());
        let (s, k) = l.step(self, 21)?;
        if s != 0 {
            return Err(l.error(self, s, k, &[], None));
        }
        Ok(())
    }
    #[inline(never)]
    pub(super) fn node_if(&mut self, span: Span, out: &mut Vec<Node>) -> R<()> {
        let mut l = Loan::new(self)?;
        let initial = self.view_depth;
        l.f[7] = view_index(initial);
        let mut conds = vec![];
        let mut arms = vec![];
        let mut otherwise = vec![];
        let count = loop {
            let (s, k) = l.step(self, 22)?;
            self.view_depth = initial + l.f[8] as usize;
            let response = (|| -> R<()> {
                match s {
                    101 => conds.push(self.expr()?),
                    110 => {
                        let body = self.view_block()?;
                        l.f[5] = view_index(body.len());
                        if l.f[0] == 3 {
                            otherwise = body
                        } else {
                            arms.push(body)
                        }
                    }
                    121 => {
                        let first = self.retired.len();
                        let edit = self.edits.len();
                        self.node(&mut otherwise)?;
                        self.retired[first].id = "syntax-else-keyword";
                        self.edits[edit] = crate::migrate::Edit::new(
                            l.span(self, l.f[12]),
                            l.span(self, l.f[13]),
                            l.output(),
                        );
                    }
                    0 => {}
                    _ => return Err(l.error(self, s, k, &[], None)),
                }
                Ok(())
            })();
            self.view_depth = initial;
            response?;
            if s == 0 {
                break k;
            }
        };
        for i in (0..count as usize).rev() {
            let at = l.span(self, l.rows[2 * i]);
            self.put_extent(at, l.rows[2 * i + 1]);
            otherwise = vec![Node::When {
                tag: 0,
                cond: conds.pop().unwrap(),
                then: arms.pop().unwrap(),
                otherwise,
                span: at,
            }];
        }
        let _ = span;
        out.extend(otherwise);
        Ok(())
    }
    #[inline(never)]
    pub(super) fn node_for(&mut self, span: Span, out: &mut Vec<Node>) -> R<()> {
        let mut l = Loan::new(self)?;
        let mut list = None;
        let mut key = None;
        let mut body = vec![];
        let mut empty = vec![];
        let wrap = loop {
            let (s, k) = l.step(self, 23)?;
            if l.f[10] != NONE && l.f[12] != NONE {
                self.names
                    .names
                    .insert(l.span(self, l.f[12]), l.span(self, l.f[11]));
            }
            match (s, k) {
                (101, 0) => list = Some(self.expr()?),
                (101, 1) => key = Some(self.expr()?),
                (122, _) => {
                    key = self.implicit_collection_key(list.as_ref().unwrap(), &l.name(k), span);
                    l.f[5] = key.is_some() as u32;
                }
                (110, 0) => body = self.view_block()?,
                (110, 1) => empty = self.view_block()?,
                (0, _) => break k,
                _ => return Err(l.error(self, s, k, &[], None)),
            }
        };
        let list = list.unwrap();
        self.put_extent(span, l.f[13]);
        let node = Node::Each {
            tag: 0,
            var: l.name(l.f[11]),
            index: (l.f[12] != NONE).then(|| l.name(l.f[12])),
            list: list.clone(),
            key: key.unwrap(),
            body,
            span,
        };
        out.push(if wrap == 1 {
            self.wrap_for_empty(list, node, empty, span)
        } else {
            node
        });
        Ok(())
    }
    #[inline(never)]
    pub(super) fn node_match(&mut self, span: Span, out: &mut Vec<Node>) -> R<()> {
        let mut l = Loan::new(self)?;
        let mut children = Box::<MatchChildren>::default();
        loop {
            let (s, k) = l.step(self, 24)?;
            match (s, k) {
                (101, _) => children.subject(self, &mut l)?,
                (110, 0) => children.some = self.view_block()?,
                (110, 1) => children.none = self.view_block()?,
                (123, _) => children.arm(self, &mut l, k)?,
                (0, _) => {
                    self.put_extent(span, l.f[13]);
                    children.publish(&l, k, span, out);
                    return Ok(());
                }
                _ => return Err(l.error(self, s, k, &[], None)),
            }
        }
    }
}

// Keep expression, arm and Node temporaries out of the recursive view
// frame. The reference suite parses 254 nested matches on a 2 MiB stack.
#[derive(Default)]
struct MatchChildren {
    subject: Option<Expr>,
    some: Vec<Node>,
    none: Vec<Node>,
    arms: Vec<ViewMatchArm>,
}
impl MatchChildren {
    #[inline(never)]
    fn subject(&mut self, p: &mut Parser<'_>, l: &mut Loan) -> R<()> {
        self.subject = Some(p.expr()?);
        l.f[5] = u32::from(p.is_enum_match_ahead());
        Ok(())
    }
    #[inline(never)]
    fn arm(&mut self, parser: &mut Parser<'_>, l: &mut Loan, k: u32) -> R<()> {
        let disabled = l.f[20] == 2;
        let mut child = |p: &mut Parser<'_>| {
            let at = l.span(p, k);
            let pattern = p.parse_match_pattern(at)?;
            let (s, k) = l.step(p, 24)?;
            if s != 110 {
                return Err(l.error(p, s, k, &[], None));
            }
            let body = p.view_block()?;
            Ok(ViewMatchArm {
                pattern,
                body,
                span: at,
            })
        };
        if disabled {
            parser.discarding(child)?;
        } else {
            self.arms.push(child(parser)?);
        }
        Ok(())
    }
    #[inline(never)]
    fn publish(self: Box<Self>, l: &Loan, variant: u32, span: Span, out: &mut Vec<Node>) {
        let Self {
            subject,
            some,
            none,
            arms,
        } = *self;
        let subject = subject.unwrap();
        out.push(match variant {
            5 => Node::Match {
                tag: 0,
                subject,
                some: (l.name(l.f[11]), some),
                none,
                span,
            },
            6 => Node::MatchArms {
                tag: 0,
                subject,
                outcome: None,
                arms,
                span,
            },
            _ => unreachable!(),
        });
    }
}
pub(super) fn heading_tag(word: String, span: Span, attrs: &mut Vec<Attr>) -> R<String> {
    let mut keys = vec![];
    #[cfg(cs_view_audit)]
    if skip_view(20) {
        return Ok(word);
    }
    let mut names = vec![];
    let size = capacity(
        1,
        0,
        attrs.len(),
        attrs.iter().map(|a| a.name.len()).sum(),
        word.len(),
        span,
    )?;
    for a in attrs.iter() {
        names.extend(a.name.as_bytes());
        keys.push(view_index(names.len()));
    }
    // Output is a fixed tag expansion or a diagnostic naming one of two keys.
    let mut dst = vec![0; size.min(256)];
    let mut f = [0; 32];
    let mut ts = [0; 11];
    ts[0] = 9;
    let trace = Trace::begin(20, 0, &ts, &[], &f, &[], &keys, &names, word.as_bytes());
    let r = view_ffi::cs_view_step(
        20,
        0,
        &ts,
        &[],
        &mut f,
        &mut [],
        &keys,
        &names,
        word.as_bytes(),
        &mut dst,
        &mut [],
    )
    .unwrap();
    #[cfg(cs_view_audit)]
    hit_view(20);
    if r.status != 0 && r.status < 100 {
        return Err(refused(r.status, span));
    }
    if let Some(t) = trace {
        t.finish(r.status, r.value, &f, &[], &dst, &[])
    }
    if r.status != 0 {
        return Err(SyntaxError {
            id: diagnostic(r.status),
            span: attrs[r.value as usize].span,
            message: String::from_utf8(dst[..f[3] as usize].to_vec()).unwrap(),
        });
    }
    if r.value == 0 {
        return Ok(word);
    }
    let mut data = std::str::from_utf8(&dst[..f[3] as usize])
        .unwrap()
        .split('\0');
    let tag = data.next().unwrap();
    attrs.push(Attr {
        name: data.next().unwrap().into(),
        value: Expr::Str(data.next().unwrap().into(), span),
        span,
        written: true,
    });
    attrs.push(Attr {
        name: data.next().unwrap().into(),
        value: Expr::Number(r.value as f64, span),
        span,
        written: true,
    });
    Ok(tag.into())
}
