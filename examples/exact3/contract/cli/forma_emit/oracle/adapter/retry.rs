        let (retry, next, outside) = next_css(header, first, &tokens, &said, &mut refused);
        tokens = next;
        if !retry {
            break (text, folded, outside);
        }
