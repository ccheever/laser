"""Two batches of independent faults. Each has a distinct witness that
does not exercise the other changed rules. The per-file kmutate sweep
in check.sh mutate also runs its faults individually."""
from pathlib import Path
import os, subprocess
source=Path('tests.lsrk').read_text()
faults=[
    ('ast_180','R1 nullish right precedence','f.op=CS_NONE\n    f.state=CS_EX_RIGHT\n    return 2','f.op=CS_NONE\n    f.state=CS_EX_RIGHT\n    return 3'),
    ('ast_181','R2 logical precedence',r'\x05\x05\x05\x05\x03\x02"',r'\x05\x05\x05\x05\x02\x02"'),
    ('ast_186','R11 percent before list close',' or cs_ex_is(tokens:, text:, i: p.pos+1, word: b"]") or cs_ex_is(tokens:, text:, i: p.pos+1, word: b"}")',' or cs_ex_is(tokens:, text:, i: p.pos+1, word: b"}")'),
    ('ast_172','nullish completion','    return cs_p_ternary(edit p:, tokens:, text:, edit f:)\n  f.left=', '    f.state=CS_EX_INFIX\n    return CS_EX_AGAIN\n  f.left='),
    ('ast_189','unary completion','if f.prec==9:\n    f.state=CS_EX_DONE','if f.prec==10:\n    f.state=CS_EX_DONE'),
    ('style_shorthand','bare style name','if h.step==3 and h.info==0 and base_compare','if h.info==0 and base_compare'),
    ('ast_152','ternary completion','edit f:, next: CS_EX_DONE)','edit f:, next: CS_EX_INFIX)'),
    ('ast_158','percent column adjacency','if at.line!=t.span.line or at.end_col!=t.span.col: return false','if at.line!=t.span.line: return false'),
    ('ast_155','fragment holes','if kind>=2 and kind<=4:', 'if kind>=1 and kind<=4:'),
    ('ast_171','retired arm edit','edit buf:, value: b"case _")','edit buf:, value: b"case x")'),
    ('look_0','arrow lookahead','if mode==0: return cs_p_arrow_ahead(p:, tokens:, text:)','if mode==0: return false'),
    ('ast_3','boolean literal','word: b"true"): flag=1','word: b"true"): flag=0'),
    ('ast_111','numeric carrier','word: b"number"): carrier=1','word: b"number"): carrier=0'),
    ('ast_115','duration conversion','f64_from_bits(bits)*1000.0','f64_from_bits(bits)*100.0'),
    ('ast_49','template text','if t.kind==10:\n      let name=cs_ex_name','if t.kind==9:\n      let name=cs_ex_name'),
    ('template_capacity','marker limit','if tail.count>=tokens.len/11: return false','if tail.count>=tokens.len/11: return true'),
    ('ast_134','deferred method','r.start!=r.end and (cs_is_method(name)','r.start==r.end and (cs_is_method(name)'),
    ('ast_39','match bindings','c: f.second, d: f.third, at: place','c: f.third, d: f.second, at: place'),
    ('source_limits','source depth','if p.depth>=64:', 'if p.depth>64:'),
    ('build_limits','tree depth','if p.last<=100:', 'if p.last<100:'),
    ('surface_15','empty Slate enum','if h.count==0: return cs_ex_word_error','if h.count==1: return cs_ex_word_error'),
    ('surface_19','tag adjacency','at.col!=h.end_col','at.col==h.end_col'),
    ('surface_28','optional type','if h.opt==0:', 'if h.opt==1:'),
    ('surface_32','signed bound','if neg: return t.bits^(as_u64(1)<<63)','if neg: return t.bits'),
    ('surface_41','vocabulary default','if star:\n      if h.key!=CS_NONE:', 'if not star:\n      if h.key!=CS_NONE:'),
    ('positional_request','positional slot','if h.first==0 and cs_p_peek_kind', 'if h.first==1 and cs_p_peek_kind'),
    ('surface_70','slot lowering','and h.opt==0 and h.limit==0: return 42','and h.opt==0 and h.limit!=0: return 42'),
    ('constructor_capacity','empty loop branches','ops[22]=1\n  ops[23]=0','ops[22]=0\n  ops[23]=1')
]

# R1 raises the operand precedence of ?? and would mask A1. Check
# these faults together in a fresh copy of the clean test program.
boundaries=[
    ('ast_193','A1 retired or in coalescing','if f.prec<=2 and cs_ex_is(tokens:, text:, i: p.pos, word: b"or")','if f.prec<=1 and cs_ex_is(tokens:, text:, i: p.pos, word: b"or")'),
    ('ast_198','A3 indented ternary colon','while cs_ex_kind(tokens:, i: j)==CS_T_NEWLINE or cs_ex_kind(tokens:, i: j)==CS_T_INDENT: j+=1','while cs_ex_kind(tokens:, i: j)==CS_T_NEWLINE: j+=1'),
    ('ast_210','A4 percent before semicolon',' or cs_ex_is(tokens:, text:, i: p.pos+1, word: b";") or cs_ex_is(tokens:, text:, i: p.pos+1, word: b"{")',' or cs_ex_is(tokens:, text:, i: p.pos+1, word: b"{")'),
    ('ast_203','B2 final dollar','if src[i]!=36 or i+1>=src.len or src[i+1]!=123:', 'if src[i]!=36 or i+1>src.len or src[i+1]!=123:'),
    ('surface_82','equal-length field names','if text[s.text.start+i]!=text[t.text.start+i]: return false','if text[s.text.start+i]!=text[t.text.start+i]: return true'),
]

def reject(label, batch):
    program=source
    for case,name,a,b in batch:
        assert program.count(a)==1,(name,program.count(a))
        program=program.replace(a,b)
    Path(label+'.lsrk').write_text(program)
    p=subprocess.run([os.environ['LASER'],'test',label+'.lsrk'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    Path(label+'.log').write_text(p.stdout)
    assert p.returncode and '3-arm parity' in p.stdout,p.stdout[-1200:]
    for case,name,a,b in batch:
        assert f'FAIL test_cs_ex_{case}:' in p.stdout,(case,name,p.stdout[-1000:])
        print(name,'refused by',case)

reject('fault',faults)
reject('boundaries',boundaries)
