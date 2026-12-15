# Work on the scratch production module only. Preserve its tests verbatim.
native=(root/'rust/store/sqlite/src/native.rs').read_text()
def replace(start, end, text):
    global native
    i=native.index(start)
    j=native.index(end,i+len(start))
    native=native[:i]+text+native[j:]

replace('value.is_empty() || record_bytes(', ' =>', 'sq_k::sq_cell(key.len() as u32, value.len() as u32, local_payload as u64).unwrap()')
replace('fn record_bytes(', 'fn old_id(', '')
(src/'native.rs').write_text(native)
