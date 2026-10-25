#!/usr/bin/env python3
"""Splice the exact S1 step behind the generic ident_end calling convention.

The bridge is unverified. It uses a dummy output record and clamps the returned
cursor to the caller's limit; non-letter starts use the original scalar body.
@ref LLP 0002.003#115-for-ccheever — measure the existing proved primitive first.
"""
import argparse
import re

import image
import instrument
import optimize


def splice(mode):
    m, code, fs = image.load_image()
    if mode == 'postopt-s1':
        m, code, positions = instrument.load_generated('postopt')
        by_name = {f['name']: f for f in fs}
        fs = [{**by_name[f['name']], **f} for f in positions]
    f = next(f for f in fs if f['name'] == 'ident_end')
    frame = (image.ALLOC / 'Frames/F08.lean').read_text()
    baseoff = f['frame'] + int(re.search(r'DescriptorHome.mk "b" (\d+)', frame)[1])
    startoff = next(h['offset'] for h in f['homes'] if h['name'].startswith('start@'))
    limitoff = next(h['offset'] for h in f['homes'] if h['name'].startswith('limit@'))
    temp = int(re.search(r'temporaries := \[(\d+)', frame)[1])+f['frame']
    private_save = (temp+15)//16*16
    assert private_save+176 <= f['frame']+f['bytes']
    changes = optimize.prototype('combined', code, fs) if mode == 'combined-s1' else {}
    wrapper = [
        f'ldr x0, [x6, #{baseoff}]', f'ldr x1, [x6, #{startoff}]',
        f'ldr x2, [x6, #{limitoff}]', 'cmp x1, x2', 'b.hs S4_scalar_ident',
        'ldrb w8, [x0, x1]', 'cmp x8, #95', 'b.eq S4_vector_ident',
        'orr x8, x8, #32', 'sub x8, x8, #97', 'cmp x8, #25',
        'b.hi S4_scalar_ident', 'S4_vector_ident:',
        f'mov x20, #{private_save}', 'add x20, x6, x20',
        'str x6, [x20]', 'str x30, [x20, #8]', 'str x2, [x20, #16]',
        *[f'str q{r}, [x20, #{32+16*(r-8)}]' for r in range(8, 16)],
        'add x2, x20, #160', 'mov x3, #0', 'mov x4, #0',
        'bl _ident_step_image',
        *[f'ldr q{r}, [x20, #{32+16*(r-8)}]' for r in range(8, 16)],
        'ldr x2, [x20, #16]', 'cmp x1, x2', 'csel x1, x1, x2, lo',
        'ldr x6, [x20]', 'ldr x30, [x20, #8]',
        f'str x1, [x6, #{f["results"][0]}]', 'ret', 'S4_scalar_ident:',
    ]
    changes[f['start']] = wrapper + changes.get(f['start'], [code[f['start']]])
    path = image.emit(m, code, fs, mode, changes)
    s1 = (image.ROOT / 'validator/lower/ident_step.s').read_text()
    text = path.read_text().replace('.globl _experiment_image_end\n', s1+'\n.globl _experiment_image_end\n')
    path.write_text(text)
    print(path)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=['s1', 'combined-s1', 'postopt-s1'])
    splice(parser.parse_args().mode)
