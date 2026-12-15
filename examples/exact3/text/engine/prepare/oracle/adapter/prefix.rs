            let mut row=[advances[i],ew.0,ew.1,styles[c_style].letter_spacing.to_f64(),styles[c_style].word_spacing.to_f64(),prefix[i],edge_prefix.last().copied().unwrap_or_default(),removed_edge_prefix.last().copied().unwrap_or_default()];
            let trailing=whitespace::phase_two(styles[c_style].white_space);
            assert!(engine_k::te_measure_cell(&mut row,c.is_text(),c.ch()==' ',c.ch()==' ' && trailing==whitespace::Trailing::Remove).unwrap());
            advances[i]=row[0];
            prefix.push(row[5]);
            if has_edges {
                edge_prefix.push(row[6]);
                removed_edge_prefix.push(row[7]);
            }
