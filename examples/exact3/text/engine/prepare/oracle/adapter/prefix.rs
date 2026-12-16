            let style = &styles[c_style];
            batch[used] = engine_k::TePrepareMeasure {
                advance: advances[i], left: ew.0, right: ew.1,
                letter: style.letter_spacing.to_f64(), word: style.word_spacing.to_f64(),
                cp: c.ch() as u32, style: c_style.try_into().unwrap(),
                level: merged.level(i).unwrap_or(255) as u32,
                trailing: whitespace::phase_two(style.white_space) as u32,
                text: c.is_text() as u8, preserve: (style.white_space == WhiteSpace::BreakSpaces) as u8,
                forced: c.is_forced_break() as u8,
                same_item: (i > 0 && c.is_forced_break() && flow.same_text_item(i - 1, i)) as u8,
                empty: c.is_empty_inline() as u8, bare: c.is_undecorated_empty() as u8,
                source: (c.is_empty_inline() && !flow.source(i).is_empty()) as u8,
                undecorated: (c.is_empty_inline() && flow.opening_decorations_at(c.byte()).last() == Some(false)) as u8,
                collapses: whitespace::collapses(style.white_space) as u8, place: c.is_place() as u8,
            };
            used += 1;
            if used == batch.len() || i+1 == cells {
                let mut out = [engine_k::TePrepareOutput::default(); 32];
                assert!(engine_k::te_prepare_forward(
                    &mut scan, &batch[..used], &mut out[..used], settings.applies(PlaceRule::LeadingTrim)
                ).unwrap());
                for row in &out[..used] {
                    if !inline_trims {
                        trim_start[prefix.len()-1] = row.first;
                        trim_end.push(row.last);
                    }
                    prefix.push(row.prefix);
                    if has_edges {
                        edge_prefix.push(row.edges);
                        removed_edge_prefix.push(row.removed);
                    }
                    if row.limit != 0 {
                        break_space_items.push(row.begin as usize..row.limit as usize);
                    }
                }
                used = 0;
            }
        }
        if scan.limit != 0 {
            break_space_items.push(scan.begin as usize..scan.limit as usize);
        }
        let all_text_no_shy = scan.complex == 0;
        if !inline_trims {
            trim_start[cells] = scan.first;
            for flags in trim_start[..cells].rchunks_mut(32) {
                for _ in 0..flags.len() { charge!(work); }
                assert!(engine_k::te_prepare_backward(&mut scan, flags).unwrap());
            }
            if scan.trim_front == 0 { trim_start = Vec::new(); }
            if scan.trim_back == 0 { trim_end = Vec::new(); }
        }
