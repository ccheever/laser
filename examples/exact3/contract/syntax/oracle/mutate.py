"""Each change has to fail an actual test on the joined implementation."""
from pathlib import Path
import os,subprocess
original=Path("syntax.lsrk").read_text()
tests=Path("cases.lsrk").read_text()[len(original):]
cases=[
    (r'px\x00ms',r'zz\x00ms','unit_suffixes'),
    ('rt.kind=CS_BOM','rt.kind=CS_ERROR','raw'),
    ('if b==34: quoted=false','if b==34: quoted=true','template'),
    ('if valid==as_u64(src.len): return CS_NONE','if valid!=0: return CS_NONE','raw_retry'),
    ('if idx>=raw.len/5: return false','if idx+1>=raw.len/5: return false','raw_retry'),
    ('if pos==0 or src[pos-1]>=128','if pos<=5 or src[pos-1]>=128','tables'),
    ('tokens[i+5]=idx','tokens[i+5]=CS_NONE','private_rows'),
    ('a.source_id==b.source_id','a.expression==b.expression','ordering'),
    ('words[0]=span.line','words[0]=span.col','ordering'),
    ('src: b"framenavigate"','src: b"badnavigate"','event_credit'),
    ('if end==CS_NONE:\n    st.status=CS_TEXT_FULL\n    return false\n  let i=st.count','if end==CS_NONE:\n    st.status=CS_TOKEN_FULL\n    return false\n  let i=st.count','no_publication'),
    ('st.status=CS_ERRORS_FULL','st.status=CS_TOKEN_FULL','no_publication'),
    ('r.tokens_left=r.tokens_left-st.count','r.tokens_left=r.tokens_left','no_publication'),
    ('const CS_T_INDENT: u32=7','const CS_T_INDENT: u32=8','vector_'),
    ('if st.delims!=st.braces: return true','if st.delims!=0: return true','vector_'),
    ('st.errors>=CS_MAX_REFUSALS','st.errors>=CS_MAX_REFUSALS-1','vector_'),
    ('bits: value.bits,','bits: value.bits+1,','vector_'),
    ('code: cp, next: after','code: cp+1, next: after','vector_'),
    ('if not cs_midi_bytes(', 'if cs_midi_bytes(', 'vector_'),
    ('if st.delims==0 and last.kind==CS_T_PUNCT:', 'if st.delims!=0 and last.kind==CS_T_PUNCT:', 'vector_'),
    ('let col=rt.col+st.offset','let col=rt.col','vector_'),
    ('r.count=0\n  if first:', 'r.count=1\n  if first:', 'vector_'),
    ('src: b"option<"','src: b"optional<"','display_'),
    ('if cp==9:', 'if cp==7:', 'display_'),
    (r'blur\x00copyText',r'blur\x00copytext','vocabulary'),
]
for index,(old,new,expected) in enumerate(cases):
    assert original.count(old)==1,old
    path=Path(f"seed{index}.lsrk")
    suffix = tests.split('fn cs_verify_vector(')[0]
    if expected=='vector_':
        # The boundary batches at the front include all lexer mutation targets.
        suffix = tests.split('const CS_BATCH_6:')[0]
    if expected=='display_':
        suffix = tests[tests.index("fn cs_verify_type("):]
    path.write_text(original.replace(old,new)+suffix)
    run=subprocess.run([os.environ['LASER'],'test',str(path)],capture_output=True,text=True)
    log=run.stdout+run.stderr
    path.with_suffix('.log').write_text(log)
    if run.returncode==0 or f'FAIL test_cs_{expected}' not in log:
        raise SystemExit(f"{old} survived or failed for another reason\n{log}")
    print(f"seed {index} rejected by test_cs_{expected}")
