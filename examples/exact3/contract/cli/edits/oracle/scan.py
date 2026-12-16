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
