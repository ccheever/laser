"""Reject known silent miscompilations before a joined unit reaches Laser."""
import collections
import re

BUILTINS=set('take take_mut tail tail_mut at as_mut_slice as_slice fixed_new as_u8 as_u32 as_u64 as_i64 read_u16_le read_u32_le read_u64_le f32_to_bits f32_from_bits eq_at'.split())

def audit(unit):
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
    for ty,n in re.findall(r'FixedArray\[([iuf]\d+), *(\d+)\]',code):
        if int(ty[1:])*int(n)>4096*8:raise ValueError(('large wasm local',ty,n))
    if re.search(r'Slice\[i64\]|\bArena\[',code):raise ValueError('invalid portable storage')
    constants=re.findall(r'^const (\w+): f32',code,re.M)
    for line in code.splitlines():
        if re.search(r'\b\d+\.\d+\b|\b(?:'+'|'.join(constants)+r')\b',line):
            if not re.fullmatch(r'\s*(?:let|var|const) \w+: f32\s*=\s*-?[.\w]+',line):
                raise ValueError('bind floating point operands first: '+line)
