"""Check borrowed field ranges and transport values against the original private helpers."""
import json
from pathlib import Path

def tests(root, rust, lit):
    data = json.loads((root/'oracle/sections.json').read_text())
    code = []
    card = (rust/'contract/cli/src/vocab/card.md').read_bytes()
    concepts = (rust/'contract/cli/src/vocab/concepts.md').read_bytes()
    all_rows = next(x for x in (root/'oracle/guides.tsv').read_text().splitlines() if x.startswith('concepts\t'))
    cells = bytes.fromhex(all_rows.split('\t')[2]).split(b'\0')[:-1]
    tags = data[3].encode().split(b'\0')[:-1]
    for kind, doc, marker, fields in [(0,card,b'\n## rules',[data[0].encode()]),(1,card,b'\n## tags',tags),(2,concepts,b'\n## ',cells)]:
        pos = doc.index(marker)+len(marker)
        expected = []
        for i, field in enumerate(fields):
            start = doc.index(field, pos)
            pos = start+len(field)
            if kind == 1 or (kind == 2 and i%4 == 2):
                values = field.split() if kind==1 else (field.split(b', ') if field else [])
                expected.append(len(values))
                for value in values:
                    begin = doc.index(value, start, pos)
                    start = begin+len(value)
                    expected.extend([begin,start])
            else:
                expected.extend([start,pos])
        n = len(expected)
        wire = ''.join('\\x%02x'%b for x in expected for b in x.to_bytes(4,'little'))
        code.append(f'''pub fn test_cli_views_{kind}() -> bool:
\tfacets fuel
\tvar words: FixedArray[u32,{n}]=fixed_new()
\tif cli_vocab_views(kind: {kind}, edit dst: words.as_mut_slice().take_mut({n-1}))!=-1: return false
\tif cli_vocab_views(kind: {kind}, edit dst: words.as_mut_slice())!={n}: return false
\tlet expected=b"{wire}"
\tfor i in 0..<{n}:
\t\tif words[i]!=expected.read_u32_le(i*4): return false
\treturn true
''')
    pairs = data[1].split('\0')[:-1]
    ordered = ''.join(a+'\0'+b+'\0' for a,b in sorted(zip(pairs[::2],pairs[1::2])))
    lines = [x[2:] for x in data[2].rstrip('\n').splitlines()]
    steps = [x[2:] for x in data[4].splitlines()]
    for kind, value in enumerate([ordered,'\0'.join(lines[:-1])+'\0',lines[-1],'\0'.join(steps)+'\0']):
        n = len(value.encode())
        code.append(f'''pub fn test_cli_fields_{kind}() -> bool:
\tfacets fuel
\tvar bytes: FixedArray[u8,{n}]=fixed_new()
\tif cli_vocab_fields(kind: {kind}, edit dst: bytes.as_mut_slice().take_mut({n-1}))!=-1: return false
\tif cli_vocab_fields(kind: {kind}, edit dst: bytes.as_mut_slice())!={n}: return false
\treturn bytes.as_slice().eq_at(0,{lit(value)})
''')
    code.append('''pub fn test_cli_view_kinds() -> bool:
\tfacets fuel
\tvar words: FixedArray[u32,1]=fixed_new()
\tvar bytes: FixedArray[u8,1]=fixed_new()
\tif CLI_V_OVERRIDES_COUNT>29: return false
\tif cli_vocab_views(kind: 3, edit dst: words.as_mut_slice())!=-2: return false
\treturn cli_vocab_fields(kind: 4, edit dst: bytes.as_mut_slice())==-2
''')
    return '\n'.join(code)
