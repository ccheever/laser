"""Harvest diagnostic literals and original format expressions for a Rust probe."""
import re, os
from pathlib import Path

def harvest(work, call):
    tree=Path(os.environ['RUST_TREE'])/'engine/js-carrier/src'
    src=(tree/'lib.rs').read_text()+(tree/'account.rs').read_text()+(tree/'deadline.rs').read_text()
    patterns=['app.ts requires a runaway','app.ts requires a bundle','app.ts release requires',
              'The app.ts module thread','app.ts has no verified','app.ts bundle deadline',
              'app.ts"', 'app.bundle.mjs"', 'exact-app-module"', '[js:bundle-timeout]',
              'the app.ts module thread panicked','start app.ts\'s module thread','app.ts: {why}',
              '[wire:v2] encode {','[wire:v2] decode {','[wire:v2] encode reply',
              '[wire:v2] decode reply {}: {','[wire:v2] decode reply {}: unexpected',
              'app.ts {source}: {warning}', '{source}: {why}']
    fmt=['fn main(){','let source="π";let why="bad";let warning=why;let err=123u32;']
    for i,start in enumerate(patterns,1):
        lit=re.search('"'+re.escape(start)+(r'[^"]*"' if not start.endswith('"') else ''),src)[0]
        if i==10:
            for s,n in [(0,0),(0,999999),(0,1000000),(0,123456789),(1,0),(1,1000000),
                        (4,90000000),(30,987654321),(18446744073709551615,999999999)]:
                fmt.append(f'println!("10 {s} {n} {{}}",format!({lit},std::time::Duration::new({s},{n}).as_millis()));')
        else:
            fmt.append(f'println!("{i} 0 0 {{}}",format!({lit}'+(',source' if i==11 or 14<=i<=18 else '')+'));')
    (work/'format.rs').write_text('\n'.join(fmt)+'}')
    call('rustc','--edition=2021','format.rs','-o','format')
    return call('./format')

def literal(data):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in data)+'"'

def render():
    lines=[]
    for i,row in enumerate(Path('oracle/messages.txt').read_text().splitlines()):
        code,s,n,text=row.split(' ',3)
        name='π' if int(code) in [10,11,14,15,16,17,18,19,20] else ''
        detail='123' if int(code) in (14,16,17) else 'bad'
        lines += ['@export_abi',f'pub fn test_jc_text_{i}() -> bool:',
                  '\tvar dst: FixedArray[u8,192]=fixed_new()',
                  f'\tlet n=jc_message(code: {code}, name: {literal(name.encode())}, detail: {literal(detail.encode())}, seconds: {s}, ns: {n}, edit dst: dst.as_mut_slice())',
                  f'\treturn n=={len(text.encode())} and dst.as_slice().eq_at(0,{literal(text.encode())})']
    return '\n'.join(lines)+'\n'
