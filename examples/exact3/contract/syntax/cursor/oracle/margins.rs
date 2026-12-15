        let mut state = [p.line_count, 0, 0, 0, 0];
        let mut bytes = vec![0; 128];
        for (attr, start, end) in p.margin_ranges {
            if let Some(n) = source_text(src, start, Some(end), &mut p.lines, &mut state, &mut bytes) {
                let span = Span::at(state[1], state[2], state[3], state[4]);
                let value = std::str::from_utf8(&bytes[..n]).unwrap().into();
                file.names.margin_values.insert(attr, (span, value));
            }
        }
    }
