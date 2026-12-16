"""Generate calls from the pinned signatures, never implementation code for K."""
import re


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
        if name == 'frame_phase':
            for n in ('0.1f32', 'f32::MAX', 'f32::NAN', 'f32::NEG_INFINITY', 'f32::from_bits(1)'):
                yield index, name, [n], code
        if 'first:#x' in (src/'refusal.rs').read_text().split('    '+name+'(')[1].split('\n')[0]:
            for first in (0, 9, 10, 15, 16):
                yield index, name, [fields[0], str(first)+'u32', *fields[2:]], code


def prepare(work, src):
    lines = ['fn catalog() {', 'use exact_gpu_device::VertexFormat;']
    for index, name, fields, code in calls(src, True):
        params = ','.join(fields)
        call = f'actual::{name}({params})'
        if name == 'pixel_fit':
            call = f'actual::raise_pixel_fit({call})'
        typed = ','.join(f'({item}).into()' for item in fields)
        lines.append(f'capture({index}, "{code}", &[{typed}], || {call});')
    (work/'catalog.rs').write_text('\n'.join(lines) + '\n}\n')
