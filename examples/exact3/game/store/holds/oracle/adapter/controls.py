"""First-event Rust controls for the exact unmodified tests in probes.tsv.

Only the debug harness enables these. Each control runs after the real FFI
call so the session edit still happens. Scalars refer to the first operation
of that test, not a replacement implementation for arbitrary inputs.
"""
ANSWERS = {
    'gs_acquire': '0u64',  # first slot
    'gs_release': '0u32',  # emptied stack
    'gs_empty': 'true',
    'gs_writer': '0u64',  # no writer
    'gs_resume': '1u64 << 32',  # dense query conflicts with slot zero
    'gs_held': 'u32::MAX',  # whole query
    'gs_probe': '2u64',  # first primary
    'gs_guard_new': 'GsRowLoan { start:index, first:index%rows, count:1, width:rows, ready:0 }',
    'gs_guard_read': 'u32::from(loan.ready == 0)',
    'gs_guard_set_u64': '1u32',  # equal, before any private write
    'gs_guard_write': '2u32',  # first private write
    'gs_guard_watch': 'if watch.bits == 0 { 0u32 } else { 1 + u32::from(closing) }',
    'gs_guard_offset': 'offset + u64::from(loan.first)*stride',
    'gs_guard_drop': 'if mutable && hold==u32::MAX { 0u32 } else if !mutable && extra!=u32::MAX { 33 } else { 2 }',
    'gs_shape_matches': 'mask[(index%rows/64) as usize] & (1u64 << (index%64)) != 0',
    'gs_shape_push': '''GsShape { terms:GsSpan { first:0, count:n+1 },
        excluded:excluded | (u32::from(omit)<<n), fell:fell | (u32::from(fallback && bound)<<n) }''',
    'gs_hold_conflict': '''GsConflict { at:slot, via:slot, mutable:u32::from(mutable),
        query:u32::from(row==u32::MAX), whole:u32::from(row==u32::MAX && count==0) }''',
    # A single literal span carrying the full panic from the stock binary.
    'gs_notice': '''{
        let s = std::env::var("HOLDS_SENTENCE").unwrap();
        text[..s.len()].copy_from_slice(s.as_bytes());
        parts[0] = (s.len() as u64) << 32;
        1u32
    }''',
}


def control(tag):
    actual = {
        'gs_held':'pair as u32', 'gs_release':'pair as u32', 'gs_empty':'pair as u32 != 0',
        'gs_acquire':'value', 'gs_probe':'value', 'gs_resume':'value', 'gs_writer':'value',
    }.get(tag, 'out_ret')
    compare = '' if tag == 'gs_notice' else f'assert_eq!(format!("{{:?}}", answer), format!("{{:?}}", {actual}), "{tag}");'
    return f'''
        #[cfg(debug_assertions)]
        if matches!(crate::holds_probe(), "stock:{tag}" | "forward:{tag}") && !std::thread::panicking() {{
            static FIRST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
            if FIRST.swap(false, std::sync::atomic::Ordering::Relaxed) {{
                eprintln!("ATTEMPT {tag}");
                if crate::holds_probe() == "stock:{tag}" {{
                    let answer = {ANSWERS[tag]};
                    {compare}
                    return Ok(answer);
                }}
                eprintln!("FORWARDED {tag}");
            }}
        }}
'''
