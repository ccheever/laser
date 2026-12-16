"""Generate calls from the pinned signatures, never implementation code for K."""
import json
import os
from pathlib import Path
import re
import subprocess


def declarations(src):
    text = (src/'refusal.rs').read_text()
    for name, args, code in re.findall(r'^    (\w+)\((.*)\) = "(E\d+)":', text, re.M):
        yield name, dict(x.split(': ', 1) for x in args.split(', ') if x), code


def calls(src, placeholders):
    for index, (name, args, code) in enumerate(declarations(src)):
        fields = []
        for j, ty in enumerate(args.values(), 1):
            fields.append({
                "u32": f"{0xfffffff0+j}u32", "usize": f"{0x12345678+j}usize",
                "i64": "i64::MIN" if j == 5 else "-87i64", "u64": "u64::MAX",
                "f32": "-0.0f32",
                "&'static str": f'"\\x0{j}"' if placeholders else f'"β{j}\\0é"',
                "VertexFormats<'_>": "actual::VertexFormats(&[VertexFormat::Float32x2,VertexFormat::Uint32])"
            }[ty])
        yield index, name, fields, code
        # Exercise every row, including the longest one, with the widest
        # spelling for each integer and the longest negative subnormal.
        wide = {"u32": "u32::MAX", "usize": "usize::MAX", "u64": "u64::MAX",
                "i64": "i64::MIN", "f32": "-f32::from_bits(1)"}
        maximum = [wide.get(ty, value) for ty,value in zip(args.values(),fields)]
        if maximum != fields:
            yield index, name, maximum, code
        if name == 'batch_range':
            yield index, name, [*maximum[:4], 'i64::MAX', *maximum[5:]], code
        if name == 'frame_phase':
            for n in ('0.1f32', 'f32::MAX', 'f32::NAN', 'f32::NEG_INFINITY', 'f32::from_bits(1)',
                      '1e-7f32', '1e20f32', 'f32::MIN', '16777217f32', '0.3f32',
                      'f32::MIN_POSITIVE', 'f32::INFINITY', '-f32::NAN'):
                yield index, name, [n], code
        if 'first:#x' in (src/'refusal.rs').read_text().split('    '+name+'(')[1].split('\n')[0]:
            for first in (0, 9, 10, 15, 16):
                yield index, name, [fields[0], str(first)+'u32', *fields[2:]], code


def prepare(work, src):
    seeded(work, src)
    lines = ['fn catalog() {', 'use exact_gpu_device::VertexFormat;']
    for index, name, fields, code in calls(src, True):
        params = ','.join(fields)
        call = f'actual::{name}({params})'
        if name == 'pixel_fit':
            call = f'actual::raise_pixel_fit({call})'
        typed = ','.join(f'({item}).into()' for item in fields)
        lines.append(f'capture({index}, "{code}", &[{typed}], || {call});')
    (work/'catalog.rs').write_text('\n'.join(lines) + '\n}\n')


def view_modules(pinned):
    producer = (pinned/'producer.rs').read_text()
    pixel = (pinned/'pixel.rs').read_text()
    parts = [re.search('pub enum '+name+r' \{[^}]*\}', producer)[0] for name in ['Role','Sampled']]
    parts += ['mod producer {use exact_game_core::data::refusal::Fragment;',
              '#[derive(Clone,Copy)] pub struct PixelView {'+producer.split('pub struct PixelView {')[1].split('}')[0]+'}',
              pixel[pixel.index('impl PixelView {'):pixel.index('#[derive(Clone, Copy)]\npub(crate) struct PixelConfig')],'}']
    return parts


def seeded(work, src):
    parts = view_modules(src)
    for name, module in [('view','view'), ('refusal','actual')]:
        parts.append(f'#[path="{src}/{name}.rs"] mod {module};')
    (work/'seeded_modules.rs').write_text('\n'.join(parts))
    game = src.parents[1]
    log = subprocess.check_output(['cargo','build','--offline','--locked','--release',
                                   '--message-format=json','-p','exact-game-render-core'],cwd=game,text=True)
    artifacts = [json.loads(line) for line in log.splitlines() if line.startswith('{')]
    libs = {row['target']['name']:p for row in artifacts for p in row.get('filenames',[]) if p.endswith('.rlib')}
    flags = ['-Ldependency='+d for d in sorted({str(Path(p).parent) for row in artifacts for p in row.get('filenames',[])})]
    for name in ['exact_game_core','exact_gpu_device']:
        flags.extend(['--extern',name+'='+libs[name]])
    source = Path(__file__).resolve().with_name('seeded.rs')
    cmd = ['rustc','--edition=2021','--cfg','test','-C','debug-assertions=yes',
           '-C','overflow-checks=yes','-O','-Adead_code','-Aunused_imports']
    subprocess.run([*cmd,*flags,source,'-o',work/'seeded'],cwd=game,check=True)
    if 'VALUES_SEED_COMMAND' in os.environ:
        Path(os.environ['VALUES_SEED_COMMAND']).write_text(' '.join([*cmd,'$cargo_flags','oracle/seeded.rs','-o','$work/seeded']))
    (work/'seeded.txt').write_bytes(subprocess.check_output([work/'seeded'],cwd=game))
