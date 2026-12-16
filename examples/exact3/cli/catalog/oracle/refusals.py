"""Compare exact panic text and build failures on caller-supplied schemas."""
import json
import random
import struct
import subprocess

from replay import lit


def invalid():
    # All JSON errors reachable from UTF-8, including EOF on a new line.
    docs = ['[', '{', '"', '', '{"a"0}', '[1 1]', '{"a":1 "b":1}', 'nX',
            '?', '"\\z"', '01', '1e900', '"\\uDC00"', '"\t"', '{0:0}',
            '"\\uD800"', '[0,]', '1 ?','"\\uD800\\x"', '[' * 128,
            '[\n', '{"é":\n  +}', '"\\uD800\\u0041"', '["a"\n ?]']
    rng = random.Random(7171)
    for _ in range(16):
        docs.append(''.join(rng.choices(' \n\t', k=rng.randrange(30))) + rng.choice(docs[:20]))
    for doc in docs:
        yield doc, None, -2
        yield '{}', doc, -4
    for key in ['fix', 'range', 'record', 'rec\\u006frd', 'record":0,"fix']:
        yield '{"$defs":{"' + key + '":{}}}', '[', -3


def capture_invalid(binary):
    out = []
    for doc, refused, code in invalid():
        params = [binary, doc]
        if refused is not None:
            params.append(refused)
        msg = subprocess.check_output(params).decode()
        assert msg.endswith('\n') and '`help`' in msg
        out.append([doc, refused, code, msg[:-1]])
    return json.dumps(out, ensure_ascii=False, indent=2) + '\n'


def loan(doc, refused):
    # Synthetic row with no flags, targets, arguments or hosts.
    data = bytearray(92)
    struct.pack_into("<I", data, 12, 68)
    for slot in [16,32,36,40,52]:
        struct.pack_into("<I", data, 4+slot, 68)
    for slot, value in [(0, 'help'), (56, doc), (60, refused)]:
        if value is not None:
            raw = value.encode()
            struct.pack_into('<I', data, 4 + slot, len(data))
            data += struct.pack('<I', len(raw)) + raw
    return data


def replay(oracle):
    tests = ['''fn xcli_catalog_invalid(g: Slice[u8], code: i64, want: Slice[u8]) -> bool:
	facets fuel
	var failure: FixedArray[u8, 512]=fixed_new()
	var tape: FixedArray[u32, 32768]=fixed_new()
	var result: FixedArray[u8, 16384]=fixed_new()
	var doc: FixedArray[u8, 32768]=fixed_new()
	var dst: FixedArray[u8, 16384]=fixed_new()
	let n=xcli_output(g:, row: 4, edit tape: tape.as_mut_slice(), edit result: result.as_mut_slice(), edit doc: doc.as_mut_slice(), edit dst: dst.as_mut_slice())
	if n!=code: return false
	if xcli_schema_error(g:, row: 4, edit tape: tape.as_mut_slice(), edit result: result.as_mut_slice(), edit failure: failure.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(want.len-1))!=-1: return false
	let count=xcli_schema_error(g:, row: 4, edit tape: tape.as_mut_slice(), edit result: result.as_mut_slice(), edit failure: failure.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(want.len))
	if code==-2 and g.len==105 and g[104]==91:
		if failure[12]!=1 or failure[16]!=1: return false
	return count==as_i64(want.len) and dst.as_slice().eq_at(0,want)
''']
    for i, (doc, refused, code, expected) in enumerate(json.loads((oracle/'invalid.json').read_text())):
        g = loan(doc, refused)
        tests += [f'pub fn test_xcli_catalog_invalid_{i}() -> bool:', '\tfacets fuel',
                  f'\treturn xcli_catalog_invalid(g: {lit(g)}, code: {code}, want: {lit(expected)})']
    return '\n'.join(tests) + '\n'
