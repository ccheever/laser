def table(raw):
    data = bytearray()
    for line in raw.splitlines():
        x,mask=map(int,line.split())
        assert mask in (0,3)
        data.extend(x.to_bytes(3,"little"))
    return ('// Rust char::escape_debug range transitions. See oracle/debug.rs.\n'
            'const at_symbols_escaped: Slice[u8]=b"'+''.join('\\x%02x'%b for b in data)+'"\n')
