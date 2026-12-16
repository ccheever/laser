    // The single-output ABI can report only u32 counts. The actual
    // Formatter adapter drains each piece without summing these counts.
    if text.len() > u32::MAX as usize {
        let (mut start, mut used) = (0, 0usize);
        while start < text.len() {
            let mut end = (start + 16384).min(text.len());
            // Back up to the lead byte, leaving UTF-8 validation to K.
            for _ in 0..3 {
                if end == text.len() || text[end] & 0xc0 != 0x80 { break; }
                end -= 1;
            }
            let n = gc_history_display_piece(&mut dst[used..], tag, a, b, &text[start..end],
                                             start == 0, end == text.len())?;
            if n == u32::MAX { return Ok(n); }
            used += n as usize;
            start = end;
        }
        return Ok(used as u32);
    }
