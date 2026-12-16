"""Build the adapter with post-call probes, plus one Rust-answer build per entry."""
import json
import os
from pathlib import Path
import re
import subprocess
from entries import entries

here = Path(__file__).resolve().parent
out = Path(os.environ['O'])
src = out/'integrated/game/math/src'
original = Path(os.environ['RUST_TREE'])/'game/math/src'
work = out/'controls'
work.mkdir(exist_ok=True)
cases = entries(src, original)
required = {name for *_, names in cases for name in names}
seen = set()

def instrument(m):
    name, result = m[1], m[2]
    if name not in required:
        return m[0]
    seen.add(name)
    if name.startswith('gm_array_'):
        edit = 'a[0] = 123 as _;'
    elif name.endswith('_text') or name.endswith('_encode') or name in ('gm_typed','gm_joined','gm_default_bytes'):
        edit = 'dst[0] ^= 1;'
    elif name == 'gm_shader_set':
        edit = 'for s in [out_ret.mix,out_ret.sampling,out_ret.ramp,out_ret.pose] {dst[s.start as usize] ^= 1;}'
    elif name == 'gm_stream':
        edit = 'if write {dst[0] ^= 1;} else {out_ret.total += 1;}'
    elif name == 'gm_part':
        edit = 'if write {dst[0] ^= 1;} else {out_ret.size += 1;}'
    elif name == 'gm_decode':
        edit = 'words[0] ^= 0x0080_0000;'
    else:
        edit = {
            'f32':'out_ret = 123.25;', 'u32':'out_ret ^= 1;', 'u8':'out_ret ^= 1;',
            'bool':'out_ret = !out_ret;', 'GMTurn':'out_ret.sine = 123.;',
            'Vec2':'out_ret.x = 123.;', 'Vec3':'out_ret.x = 123.;',
            'Quat':'out_ret.x = 123.;', 'GMPose':'out_ret.t.x = 123.;',
            'GMShape':'out_ret.name = (out_ret.name+4)%16;',
            'GMField':'out_ret.name = 0;', 'GMAbout':'out_ret.named = !out_ret.named;',
            'GMText':'out_ret.size += 1;',
        }[result]
    assert m[0].count('Ok(out_ret)')==1, name
    return m[0].replace('Ok(out_ret)',f'if crate::change("{name}") {{ {edit} }}\n    Ok(out_ret)')

bindings = re.sub(r'^pub fn (gm_\w+)\([^\n]*? -> Result<(\w+), LaserError> \{.*?^\}',
                  instrument, (out/'bindings.rs').read_text(),flags=re.M|re.S)
assert seen == required, required-seen
(work/'bindings.rs').write_text(bindings)
(work/'shader_fns.rs').write_bytes((src/'shader_fns.rs').read_bytes())
body = (src/'lib.rs').read_text().split('#[cfg(test)]\nmod tests')[0]
body = body.replace('include!(concat!(env!("O"), "/bindings.rs"));','include!("bindings.rs");')
body = body.replace('#[cfg(test)]\nfn near_unit_scale','fn near_unit_scale')
body += '\nmod probes {\nuse super::{Data,Reader,Shape,Form,About,Writer};\n'
body += 'use crate::ffi;\n'+(here/'materialize.rs').read_text()
body += (here/'observe.rs').read_text()
body += '\nconst ENTRIES:&[(&str,&[&str])]=&[\n'
for label,_,_,symbols in cases:
    body += f'("{label}",&{json.dumps(symbols)}),\n'
body += '];\n'
vec=(original/'vector.rs').read_text()
body+=vec[vec.index('fn near_unit_scale'):vec.index('#[cfg(test)]')].replace('fn near_unit_scale','fn reference_near')
for name, module, index in [('adapter','crate',1), ('reference','exact_game_math',2)]:
    body += f'pub fn {name}(i:usize)->String {{ use {module} as m;\n'
    body += '''use m::{Lerp, Vec2,Vec3,Quat,Pose};
    let v=Vec2::new(1.,2.); let w=Vec2::new(3.,4.);
    let x=Vec3::new(1.,2.,3.); let y=Vec3::new(5.,6.,7.);
    let q=Quat::IDENTITY; let h=Quat{x:1.,y:0.,z:0.,w:0.};
    let p=Pose::IDENTITY; let r=Pose{translation:y,rotation:h,scale:x};
    match i {
'''
    for i,row in enumerate(cases):
        body+=f'{i} => format!("{{:?}}", {row[index]}),\n'
    body+='_ => unreachable!() } }\n'
body+='}\nuse probes::change;\npub use probes::{compare,adapter,reference};\n'
(work/'observed.rs').write_text(body)

def build(source, *options):
    subprocess.run(['rustc','--edition=2021','-Awarnings','-C','overflow-checks=yes',
                    '@'+str(out/'dependencies.args'), source,*options],cwd=work,check=True)

build('observed.rs','--crate-type=rlib','--crate-name=observed','-o','libobserved.rlib')
def driver(source):
    (work/'driver.rs').write_text(source)
    build('driver.rs','--extern','observed=libobserved.rlib','-C','link-arg='+str(out/'math.o'),'-o','driver')
    return subprocess.run([str(work/'driver')],capture_output=True,text=True)

main=f'''fn main(){{
    let mut ok=true;
    for i in 0..{len(cases)} {{ok &= observed::compare(i,observed::adapter);}}
    if !ok {{std::process::exit(42);}}
}}'''
control=driver(main)
if control.returncode:
    raise SystemExit('adapter control failed: '+control.stderr)

# Build a distinct return substitution at each Rust-facing call boundary.
# It still evaluates the adapter (and thus K), then returns the original
# crate's answer. This must be caught even when a call counter would pass.
refused=[]
for i,(label,_,_,symbols) in enumerate(cases):
    run=driver(f'''fn entry(i:usize)->String {{
        let actual=observed::adapter(i);
        if i=={i} {{observed::reference(i)}} else {{actual}}
    }}
    fn main() {{
        if !observed::compare({i},entry) {{std::process::exit(42);}}
    }}''')
    assert run.returncode==42 and run.stderr.splitlines()==[
        f'unused K result {label} {s}' for s in symbols], (label,run)
    refused.append(label)
# Also put the reviewer's three bypasses directly into the adapter's
# method bodies. No driver substitution is used in this build.
x1 = body.replace('sin:gm_sin,', '', 1).replace(',sqrt:gm_sqrt);', ');', 1)
number_mix=(original/'mix.rs').read_text().split('fn $name(a: f32, b: f32, t: f32) -> f32 {',1)[1].split('}',1)[0]
x1 = x1.replace('k::gm_lerp(a, b, t).unwrap()', 'use exact_game_math::shader_fns::select;'+number_mix, 1)
x1 += 'pub fn sin(x:f32)->f32{libm::sinf(x)}\npub fn sqrt(x:f32)->f32{x.sqrt()}\n'
(work/'x1.rs').write_text(x1)
build('x1.rs','--crate-type=rlib','--crate-name=observed','-o','libobserved.rlib')
seed=driver(main)
lost=sorted(line.split()[3] for line in seed.stderr.splitlines() if line.startswith('unused K result '))
assert seed.returncode==42 and lost==['mix::exact_lerp','sin','sqrt'], seed
print('X1 refused:',', '.join(lost),flush=True)
print(f'Adapter controls: {len(cases)} entries, {len(refused)} Rust answers refused',flush=True)
(out/'controls.json').write_text(json.dumps(dict(entries=len(cases),refused=refused,
    bindings=sorted(required),x1=lost),indent=2)+'\n')
