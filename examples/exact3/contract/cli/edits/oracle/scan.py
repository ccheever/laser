from pathlib import Path

def stage(repo,work):
    syntax=repo/'vendor/contract/syntax'
    parts=['from "text.lsrk" import base_validate, base_scalar','from "radix.lsrk" import base_nibble']
    for name in ['shared','lex/grammar_table','lex/text','lex/lex_raw']:
        parts.append((syntax/(name+'.lsrk')).read_text())
    parts.append('''pub fn cli_edits_token(src: Slice[u8], pos: u32, edit stack: Slice[u32]) -> u64:
  let tok=cs_raw_next(src:, start: pos, line: 1, col: 1, index: false, edit stack:)
  return (as_u64(tok.kind)<<32)|as_u64(tok.end)''')
    (work/'raw.lsrk').write_text('\n'.join(parts)+'\n')
    lower=repo/'vendor/contract/lower'
    sources=[*(syntax/(name+'.lsrk') for name in ['shared','lex/grammar_table','lex/text','lex/lib','tree/state']),
             *(lower/(name+'.lsrk') for name in ['foundation/bytes','foundation/style_table','foundation/style_names','tags/tables','tags/lookup'])]
    # As in contract/lower/oracle/join.py, keep base inside the certified
    # foundation. Limit the public surface to avoid duplicate syntax exports.
    body=[]
    for src in [*(repo/'vendor/base'/(name+'.lsrk') for name in ('fields','text','radix','cursor','number')),*sources]:
        for line in src.read_text().expandtabs(2).splitlines():
            if line.startswith('from ') or line=='@export_abi': continue
            if not line.startswith('pub fn cl_tags_'): line=line.removeprefix('pub ')
            body.append(line)
    (work/'tags.lsrk').write_text('\n'.join(body)+'\n')
