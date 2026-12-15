"""Collect build.rs answers in private directories, including panics."""
from pathlib import Path
import os, subprocess, sys
table=(Path(os.environ['RUST_TREE'])/'engine/wire/tables/actor_v2.toml').read_text()
enum=table[table.index('[enum]'):table.index('[message.')]
cases=[
 ('pinned',table),
 ('eighth',table+'\n[message.Zed]\nid = 8\nfields = ["x:u8"]\n'),
 ('fifth',table.replace('[enum]','[enum]\nAnother = ["A", "B"]')),
 ('comment','# version = 9\n'+table),
 ('underscores',table.replace('4096','4_096')),
 ('ten',table.replace('id = 7','id = 10')),
 ('reordered',table.replace(enum,'')+'\n'+enum),
 ('quotes',table.replace('"seq:u64"',"'seq:u64'")),
 *((bad,table.replace('seq:u64','seq:'+bad)) for bad in ('u128','bogus','tiny')),
 ('eleven',table.replace('"Retired"','"Retired", "Z", "T", "Y", "X", "W", "U"')),
]
out=Path.cwd()
(out/'tables').mkdir(exist_ok=True)
def literal(s):
    return 'b"'+''.join(f'\\x{c:02x}' for c in s)+'"'
with open('tables.lsrk','w') as f:
    for key,s in cases:
        (out/'tables/actor_v2.toml').write_text(s)
        r=subprocess.run([sys.argv[1]],env=dict(os.environ,OUT_DIR=str(out)),capture_output=True)
        if r.returncode: assert b'unsupported' in r.stderr, r.stderr
        expected=b'' if r.returncode else (out/'wire.mjs').read_bytes()
        print('pub fn test_wire_table_'+key+'() -> bool:', file=f)
        print('\treturn wire_page(table: '+literal(s.encode())+', expected: '+literal(expected)+')',file=f)
