"""Append the same private observer to stock and adapter scratch copies."""
import json,sys
from pathlib import Path
schema=json.loads(Path('oracle/adapter/schema.json').read_text())
print('''
fn record_effect<E: Effect>(name:&str,v:E){
    let mut p=Parameters::default();
    v.parameters(&mut p);
''')
if sys.argv[1]=='stock':
    print('let lanes=p.values.iter().flatten().map(|v|v.to_bits()).collect::<Vec<_>>();')
else:
    print('let lanes=&p.lanes[..4*p.used as usize];')
print('''
    eprintln!("{} {:?}",name,lanes);
}
fn typed_vectors(){
    let mut seed=901u32;
    for case in 0..73 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let bits=[0,0x80000000,0x7f800000,0xff800000,0x7fc00000,1,0x80000001,0x3f800000,0x7f7fffff].get(case).copied().unwrap_or(seed);
        let x=f32::from_bits(bits);
''')
for name,file,methods,fields in schema:
    for field,kind in fields:
        if kind=='ToneCurve':
            for curve in ('None','Reinhard','Filmic'):
                print(f'record_effect("ToneMap.{curve}",ToneMap{{curve:ToneCurve::{curve}}});')
            continue
        for j in range(int(kind[-2]) if kind.startswith('[f32;') else 1):
            edit=field+(f'[{j}]' if kind.startswith('[f32;') else '')
            expr={'u32':'bits','[u8; 4]':'bits.to_le_bytes()'}.get(kind,'x')
            print(f'{{let mut v={name}::default(); v.{edit}={expr}; record_effect("{name}.{edit}",v);}}')
print('''
        record_effect("Contact.edits",ContactShadows::sun([x;3]).max_distance(x).thickness(x).strength(x).fade(x,x).steps(bits));
        for preset in [LookPreset::daylight(x),LookPreset::golden_hour(x),LookPreset::twilight(x),LookPreset::night(x)] {
            record_effect("preset.grade",preset.grade);
            record_effect("preset.vignette",preset.vignette);
            record_effect("preset.bloom",preset.bloom.unwrap());
            record_effect("preset.ao",preset.ao.unwrap());
        }
    }
}''')
