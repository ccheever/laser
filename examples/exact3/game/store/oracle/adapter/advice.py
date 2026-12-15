"""Build the native fallback refusal in K, then transfer it to Rust unwinding."""


def advice(source, replace):
    # The shape judge and the web sidecar read the original rows as source
    # data. Preserve the literal table without compiling its Rust formatter.
    start = source.index('refusals! {')
    end = source.index('/// What took a refused hold')
    table = source[start:end]
    source = replace(source, 'macro_rules! refusals', '/// What took a refused hold',
                     '/* Original sidecar input.\n' + table + '*/\n')
    assert source.count(table) == 1
    start = source.index('    let row = match door')
    return source[:start] + '''
    let (index, generation) = entity.map_or((0, 0), |e| (e.index, e.generation));
    let (read, held) = (read.kind().name().as_bytes(), column.kind().name().as_bytes());
    let here = at.to_string();
    let (prior, flags) = conflict.map_or_else(|| (String::new(), 0), |c| (
        c.at.to_string(), c.query as u32 | (c.whole as u32) << 1 | (c.mutable as u32) << 2
    ));
    let mut text = vec![0; 512 + 8 * (read.len() + held.len()) + here.len() + prior.len()];
    let n = crate::k::gs_through_text(&mut text, door as u32, reading, read, held,
        index, generation, here.as_bytes(), prior.as_bytes(), flags).unwrap();
    assert_ne!(n, u32::MAX);
    text.truncate(n as usize);
    panic!("{}", String::from_utf8(text).unwrap());
}
'''
