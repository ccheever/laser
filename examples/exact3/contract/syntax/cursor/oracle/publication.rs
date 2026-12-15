    fn admit_named<'a>(
        kind: u32, what: &str, name: &str, span: Span,
        prior: impl Iterator<Item = (&'a str, Span)>,
    ) -> R<()> {
        let mut spans = Vec::new();
        let mut text = Vec::new();
        let mut keys = Vec::new();
        for (word, first) in prior {
            keys.push(text.len().try_into().unwrap());
            text.extend_from_slice(word.as_bytes());
            keys.push(text.len().try_into().unwrap());
            spans.push(first);
        }
        let r = syntax_ffi::cs_p_decl_conflict(kind, name.as_bytes(), &text, &keys).unwrap();
        match r.status {
            0 => {
                assert_eq!(r.value as usize, spans.len());
                Ok(())
            }
            21 => duplicate(what, name, span, spans[r.value as usize]),
            _ => panic!("unexpected declaration conflict result"),
        }
    }

    fn publish_file(
        &mut self, mut file: File, mut errors: Vec<SyntaxError>, normalize: bool,
    ) -> Result<File, Partial> {
        let plan = syntax_ffi::cs_p_file_outcome(
            errors.len().try_into().unwrap(), self.first_refused as u32, normalize as u32,
        ).unwrap();
        match plan {
            0 => Ok(file),
            1 => match crate::normalize_vnext::normalize_merged(&mut file) {
                Ok(()) => Ok(file),
                Err(e) => {
                    errors.push(e);
                    Err(self.partial(None, errors))
                }
            },
            2 | 3 => {
                let kept = (plan == 2).then_some(file);
                Err(self.partial(kept, ordered_errors(None, errors)))
            }
            _ => panic!("unexpected file disposition"),
        }
    }
