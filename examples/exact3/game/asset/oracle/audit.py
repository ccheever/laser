"""Reject known silent miscompilations before a joined unit reaches Laser."""
import collections
import re

BUILTINS=set('take take_mut tail tail_mut at as_mut_slice as_slice fixed_new as_u8 as_u32 as_u64 as_i64 read_u16_le read_u32_le read_u64_le f32_to_bits f32_from_bits eq_at'.split())

def audit(unit, replay=False):
    for line in unit.splitlines():
        for m in re.finditer(r'\.eq_at\(',line):
            if not re.match(r'[^,]+,\s*b"',line[m.end():]):
                raise ValueError('nonliteral eq_at: '+line[:120])
    code=re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*','',unit)
    names=collections.Counter(re.findall(r'^(?:pub )?(?:fn|const|sum|record|owner) (\w+)',code,re.M))
    duplicates=[k for k,v in names.items() if v!=1]
    if duplicates:raise ValueError(('duplicate symbol',duplicates))
    unknown=set(re.findall(r'\b(\w+)\s*\(',code))-names.keys()-BUILTINS-{'if','and','or','not','return','while','else'}
    if unknown:raise ValueError(('unknown call',unknown))
    # Production stays within 4 KiB per local. Three test-only wire fixtures
    # have their own aggregate budgets on the suite's explicit 1 MiB stack.
    budgets={'ga_chain_roundtrip':43808, 'ga_verdict_edges':7500, 'ga_many_families':6200} if replay else {}
    for body in re.split(r'(?m)^(?:pub )?fn ',code):
        name=body.partition('(')[0]
        arrays=re.findall(r'FixedArray\[([iuf]\d+), *(\d+)\]',body)
        sizes=[int(ty[1:])*int(n)//8 for ty,n in arrays]
        if name in budgets:
            if sum(sizes)>budgets[name]: raise ValueError(('large wasm fixture',name,sum(sizes)))
        elif any(size>4096 for size in sizes):
            raise ValueError(('large wasm local',name,max(sizes)))
    if re.search(r'Slice\[i64\]|\bArena\[',code):raise ValueError('invalid portable storage')
    constants=re.findall(r'^const (\w+): f32',code,re.M)
    for line in code.splitlines():
        if re.search(r'\b\d+\.\d+\b|\b(?:'+'|'.join(constants)+r')\b',line):
            if not re.fullmatch(r'\s*(?:let|var|const) \w+: f32\s*=\s*-?[.\w]+',line):
                raise ValueError('bind floating point operands first: '+line)
