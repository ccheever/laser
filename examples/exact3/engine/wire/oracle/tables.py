"""Collect build.rs answers in private directories, including panics."""
from pathlib import Path
import os, subprocess, sys
table=(Path(os.environ['RUST_TREE'])/'engine/wire/tables/actor_v2.toml').read_text()
enum=table[table.index('[enum]'):table.index('[message.')]
versions = {f"v{v}": table.replace("version = 2", f"version = {v}") for v in (32767,32768,65535,65536)}
cases=[
 ('pinned',table),
 *versions.items(),
 ('eighth',table+'\n[message.Zed]\nid = 8\nfields = ["x:u8"]\n'),
 ('fifth',table.replace('[enum]','[enum]\nAnother = ["A", "B"]')),
 ('comment','# version = 9\n'+table),
 ('underscores',table.replace('4096','4_096')),
 ('ten',table.replace('id = 7','id = 10')),
 ('reordered',table.replace(enum,'')+'\n'+enum),
 ('quotes',table.replace('"seq:u64"',"'seq:u64'")),
 *((bad,table.replace('seq:u64','seq:'+bad)) for bad in ('u128','bogus','tiny')),
 ('eleven',table.replace('"Retired"','"Retired", "Z", "T", "Y", "X", "W", "U"')),
 ('radix',table.replace('4096','0x10_00').replace('id = 1','id = 0b1001').replace('id = 7','id = 0o13')),
 ('wrap', table.replace('version = 2','version = 65539').replace('id = 7','id = -1').replace('max_depth = 64','max_depth = -1')),
 ('dotted', 'message.Zed.fields = ["key:text"]\nmessage.Zed.id = 12\n'+table),
 ('inline',table+'\n[message]\nZed = { fields = ["ok:bool"], id = 12 }\n'),
 ('quoted',table.replace('message.StreamDeltaMsg', '"message" . "StreamDeltaMsg"').replace('max_text =','"max_text" =')),
 ('escape',table.replace('seq:u64',r'seq:\u007564')),
 ('wide',table+'\n[message.Wide]\nid = 9\nfields = ['+','.join(f'"f{i}:u8"' for i in range(12))+']\n'),
 ('bad_suffix',table.replace('seq:u64','seq:u64:extra')),
 ('noise',table.replace('version = 2','note = "version=99"\nversion = 2')),

 ('unicode', table.replace('StreamDeltaMsg', r'"A\u0000\t\n\r\"\\\u0300\U000E0001口"').replace('"Active"', r'"", "é","é","", "A\n\t\\\""')),
 ('multiline',table.replace('"seq:u64"', '"""seq:u64"""').replace('\n','\r\n')),
 ('all_fields',table.replace('"seq:u64"', '"byte:u8","short:u16","yes:bool","seq:u64"')),
 ('punct',table.replace('ordering_key:text','strange key [,]:text')),
 ('tiny_ok', 'protocol={version=0,max_payload=0,max_text=0,max_alloc_bytes=0,max_items=1,max_depth=0}\nenvelope.fields=[]\nenum={}\nmessage={}'),
 ('no_enum',table.replace('[enum]','[notenum]')),
 ('no_envelope',table.replace('[envelope]','[notenv]')),
 ('no_protocol',table.replace('[protocol]','[notproto]')),
 ('no_msgs',table.replace('[message.', '[nomsg.')),
 ('bad_fields',table.replace('fields = [','fields = [0,',1)),
 ('bad_enum',table.replace('"Active"','true')),
 ('scalar_enum',table.replace('OwnerLife = [','OwnerLife = 1\nY = [')),
 ('bad_msg',table.replace('id = 1','id = false')),
 ('missing_id',table.replace('id = 1', 'other = 1')),
 ('bad_key',table.replace('id = 1', 'id = 1\nid=2')),
 ('no_colon',table.replace('seq:u64','seq')),
 ('not_fields',table.replace('fields = [','fields = 7\nY = [',1)),
 *((key,table.replace(key+' = ',key+' = 0.1\njunk = ')) for key in ('version','max_payload','max_text','max_alloc_bytes','max_items','max_depth')),
]
out=Path.cwd()
(out/'tables').mkdir(exist_ok=True)
def literal(s):
    return 'b"'+''.join(f'\\x{c:02x}' for c in s)+'"'
with open('tables.lsrk','w') as f:
    for key,s in cases:
        (out/'tables/actor_v2.toml').write_text(s)
        r=subprocess.run([sys.argv[1]],env=dict(os.environ,OUT_DIR=str(out)),capture_output=True)
        if r.returncode: assert b'panicked at' in r.stderr, r.stderr
        if key in ('u128','tiny','bogus','bad_suffix'): assert r.returncode and b'unsupported' in r.stderr
        expected=b'' if r.returncode else (out/'wire.mjs').read_bytes()
        print('pub fn test_wire_table_'+key+'() -> bool:', file=f)
        print('\treturn wire_page(table: '+literal(s.encode())+', expected: '+literal(expected)+')',file=f)

        if key in versions or key in ('pinned','unicode','all_fields','tiny_ok','bad_fields','bad_enum','bad_msg','tiny','no_colon','scalar_enum'):
            want=b'' if r.returncode else (out/'wire.rs').read_bytes()
            print('pub fn test_wire_rust_'+key+'() -> bool:', file=f)
            print('\treturn wire_source(table: '+literal(s.encode())+', expected: '+literal(want)+')',file=f)
