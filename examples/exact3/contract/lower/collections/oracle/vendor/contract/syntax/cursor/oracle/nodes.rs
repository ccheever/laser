    // Keep borrowed rows and the ABI call off the recursive parser stack.
    #[inline(never)]
    fn token_window(&self, start: usize, limit: usize) -> (Vec<u32>, Vec<u8>) {
        Self::encode_tokens(&self.tokens[start..][..limit.min(self.tokens.len() - start)])
    }

    fn encode_tokens(tokens: &[Token]) -> (Vec<u32>, Vec<u8>) {
        let mut rows = Vec::with_capacity(tokens.len() * 11);
        let mut text = Vec::new();
        for token in tokens {
            let at = text.len();
            let mut bits = 0;
            let mut unit = 0;
            let kind = match &token.kind {
                TokenKind::Ident(s) => {
                    text.extend_from_slice(s.as_bytes());
                    0
                }
                TokenKind::Number(n) => {
                    bits = n.to_bits();
                    1
                }
                TokenKind::Unit(n, u) => {
                    bits = n.to_bits();
                    unit = syntax_ffi::cs_known_unit_static(u.as_bytes()).unwrap();
                    2
                }
                TokenKind::Str(s) => {
                    text.extend_from_slice(s.as_bytes());
                    3
                }
                TokenKind::Template(_) => 4,
                TokenKind::Punct(s) => {
                    text.extend_from_slice(s.as_bytes());
                    5
                }
                TokenKind::Newline => 6,
                TokenKind::Indent => 7,
                TokenKind::Dedent => 8,
                TokenKind::Eof => 9,
            };
            let s = token.span;
            rows.extend([kind, s.line, s.col, s.end_col, s.source_id, token.raw_idx.unwrap_or(u32::MAX),
                at.try_into().unwrap(), text.len().try_into().unwrap(),
                bits as u32, (bits >> 32) as u32, unit]);
        }
        (rows, text)
    }

    #[inline(never)]
    fn node_request(&self) -> (syntax_ffi::CsResult, Vec<u8>) {
        let (rows, text) = self.token_window(self.pos, 4);
        let mut msg = vec![0; 512 + 2 * text.len()];
        let request = syntax_ffi::cs_p_node(
            self.view_depth.try_into().unwrap(), &rows, &text, &mut msg,
        ).unwrap();
        assert_ne!(request.status, u32::MAX);
        (request, msg)
    }

    fn node(&mut self, out: &mut Vec<Node>) -> R<()> {
        let (request, mut msg) = self.node_request();
        let span = self.peek().span;
        if request.status == 3 {
            self.pos += request.value as usize;
            self.record_extent(span);
            out.push(Node::Children { span });
            return Ok(());
        }
        if request.status >= 20 {
            let id = match request.status {
                20 => "syntax-view-depth",
                21 => "syntax-state",
                22 => "syntax-expected-node",
                23 => "syntax-continuation-indent",
                24 => "syntax-provide-in-view",
                25 => "syntax-stray-keyword",
                26 | 27 => "syntax-map-view",
                28 => {
                    self.next();
                    "syntax-expected-newline"
                }
                _ => panic!("invalid node refusal"),
            };
            msg.truncate(request.value as usize);
            return self.err(id, String::from_utf8(msg).unwrap());
        }
        let saved = self.view_depth;
        self.view_depth = request.value as usize;
        let result = match request.status {
            1 | 2 => {
                let TokenKind::Ident(word) = self.peek_kind().clone() else { unreachable!() };
                if request.status == 1 {
                    self.node_element(word, span, out)
                } else {
                    self.node_use(word, span, out)
                }
            }
            4 => self.node_if(span, out),
            5 => self.node_for(span, out),
            6 => self.node_match(span, out),
            7 => self.node_empty(span, out),
            8 => self.node_hole(out),
            9 => self.node_with_style(false, out),
            10 => self.node_section(false, out),
            11 => self.skip_slashdash_node(false),
            12 => {
                self.retired_view(span, "if");
                self.node_if(span, out)
            }
            13 => {
                self.retired_view(span, "for");
                self.node_for(span, out)
            }
            _ => panic!("invalid node request"),
        };
        self.view_depth = saved;
        result
    }
