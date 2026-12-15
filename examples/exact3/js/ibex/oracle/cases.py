import struct


def lit(data):
    return 'b"' + ''.join('\\x%02x' % b for b in data) + '"'


def vectors(data):
    at = 0
    i = 0
    while at < len(data):
        wide, n, m = struct.unpack_from('<III', data, at)
        at += 12
        raw = data[at:at+n]
        at += n
        expected = data[at:at+m]
        at += m
        ends = struct.unpack_from('<IIIIII', data, at)
        at += 24
        yield f"""
@export_abi
pub fn test_ibx_text_{i}() -> bool:
    facets no_gc, fuel
    let raw={lit(raw)}
    let expected={lit(expected)}
    var dst: FixedArray[u8, {m+1}]=fixed_new()
    if ibx_measure(raw:, wide: {str(bool(wide)).lower()})!={m-1}: return false
""" + ''.join(f"""    if ibx_reservation(raw:, wide: {str(bool(wide)).lower()}, left: {limit-1})!={reserved}: return false
    if not ibx_compare(raw:, wide: {str(bool(wide)).lower()}, expected:, edit dst: dst.as_mut_slice(), limit: {limit}, want: {want}): return false
""" for limit, want, reserved in zip([m-1, m, 3*m], ends[::2], ends[1::2])) + "    return true\n"
        i += 1


