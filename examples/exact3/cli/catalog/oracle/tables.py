"""Run the original Cargo build script on sandboxed copies of authored tables."""
import json,os,subprocess
from pathlib import Path

def fixtures(original):
    yield 'shipping',original,True
    yield 'other',original,False
    minimum='''hosts=["web"]
refusals=["cli.missing-verb"]
budget={verbs=1, help_bytes=7}
flag=[{name="json",help="j"},{name="strict",help="s"},{name="help",help="h"}]
[[operation]]
verb="help"
summary="one"
description="  desc  "
handler="crate::ops::help::run"
hosts=["web"]
side_effects=["writes-files"]
progress="none"
refusals=[]
cancellation="per-file"
output=' {} '
args=[{name="x",type="integer",required=false,help="range",min=-3,max=9}]
flags=[{name="find",help="find it"}]
'''
    yield 'minimum',minimum.encode(),True
    for name,before,after in [
        ('flag','name="json"','name="BAD"'),('global','name="json"','name="help"'),
        ('need','name="json"','name="js"'),('word','verb="help"','verb="two  words"'),
        ('conflict','verb="help"','verb="web"'),('need help','verb="help"','verb="start"'),
        ('duplicate','[[operation]]',minimum[minimum.index('[[operation]]'):]+'[[operation]]'),
        ('summary','summary="one"','summary=" "'),('description','  desc  ',''),
        ('host','hosts=["web"]\nside','hosts=["ios"]\nside'),
        ('optional','verb="help"','verb="help"\nhost_optional=true\nengine=true'),
        ('empty host','hosts=["web"]\nside','hosts=[]\nhost_optional=true\nside'),
        ('shadow','name="find"','name="help"'),('invalid flag','name="find"','name="?"'),
        ('arg','name="x"','name="2bad"'),('duplicate arg','name="x"','name="find"'),
        ('shadow arg','name="x"','name="json"'),('type','type="integer"','type="list"'),
        ('reverse','min=-3','min=11'),('missing',',max=9',''),('invalid bounds','type="integer"','type="path"'),
        ('effect','"writes-files"','"fly"'),('progress','"none"','"no"'),
        ('cancel','"per-file"','"always"'),('array',' {} ',' [] '),
        ('refused','summary="one"','summary="one"\nrefused="false"'),
        ('edges','min=-3,max=9','min=-9223372036854775808,max=9223372036854775807'),
    ]:
        assert minimum.count(before)==1
        yield name,minimum.replace(before,after).encode(),True

    yield 'syntax',b'bad = [',True
    yield 'missing hosts only',b'hosts = []',True
    yield 'unknown root',b'extra=true\n'+minimum.encode(),True
    yield 'duplicate key',b'hosts=[]\n'+minimum.encode(),True
    yield 'missing table',b'',True
    yield 'dotted',b'x.y=1\nx=2',True
    for name,before,after in [
        ('negative','verbs=1','verbs=-1'),
        ('extra row','verb=', 'extra=true\nverb='),
        ('debug','summary="one"',r'summary="a\u0000\u000b\b\f\n\r\t\u007f\u00a0\u200d\u0301é"'),
        ('output syntax', ' {} ', ' {bad} '),
        ('refused syntax', 'summary="one"', 'summary="one"\nrefused="[1,]"'),
        ('flag missing','name="json",',''), ('budget missing','verbs=1, ',''),
        ('budget extra','verbs=1','count=1'), ('arg missing','type="integer",',''),
        ('arg unknown','type="integer"','flavor=1'),
        ('arg min','min=-3','min=true'), ('arg bool','required=false','required=0'),
        ('arg string','help="range"','help=[]'), ('flags map','flags=[','flags2=['),
        ('flag type','flags=[{name="find",help="find it"}]','flags=[false]'),
        ('targets','summary="one"','summary="one"\ntarget={name="p",required=true}'),
        ('target type','summary="one"','summary="one"\ntarget="t"'),
        ('hosts type','hosts=["web"]\nside','hosts=3\nside'),
        ('hosts array','hosts=["web"]\nside','hosts=[3.0]\nside'),
        ('help type','help="range"','help={}'),
        ('invalid string','min=-3','min="\\t"'),
        ('row missing','summary="one"',''), ('row bool','summary="one"','summary=true'),
        ('args type','args=[{name="x",type="integer",required=false,help="range",min=-3,max=9}]','args=[true]'),
        ('budget type','budget={verbs=1, help_bytes=7}','budget=7'),
    ]:
        assert minimum.count(before)==1
        yield name,minimum.replace(before,after).encode(),True
    yield 'wrong row', (minimum.split('[[operation]]')[0]+'operation=[7]').encode(),True

def capture(tree,script,work):
    src=work/'authored'
    (src/'tables').mkdir(parents=True,exist_ok=True)
    data=(tree/'cli/tables/operations.toml').read_bytes()
    queries=[]
    packed=bytearray()
    for name,raw,unix in fixtures(data):
        env=dict(os.environ,CARGO_MANIFEST_DIR=str(src),OUT_DIR=str(src),GIT_CEILING_DIRECTORIES=str(work))
        for key in ('CARGO_CFG_UNIX','CARGO_CFG_WINDOWS','CARGO_CFG_TARGET_ENV','GIT_DIR','GIT_WORK_TREE'):
            env.pop(key,None)
        if unix: env['CARGO_CFG_UNIX']='1'
        dest=src/'table.rs'
        dest.unlink(missing_ok=True)
        (src/'tables/operations.toml').write_bytes(raw)
        p=subprocess.run([script],cwd=src,env=env,capture_output=True)
        assert p.returncode in (0,1),p.stderr
        assert dest.exists()==(p.returncode==0) and bool(p.stderr)==(p.returncode==1),name
        out=p.returncode.to_bytes(4,'little')+(p.stderr if p.returncode else dest.read_bytes())
        queries.append([name,unix,len(packed),len(raw),len(out)])
        packed.extend(raw)
        packed.extend(out)
    (work/'tables.bin').write_bytes(packed)
    (work/'tables.json').write_text(json.dumps(queries)+'\n')

def tables(oracle):
    from replay import lit
    payload=(oracle/'tables.bin').read_bytes()
    rows=json.loads((oracle/'tables.json').read_text())
    tests=['''fn xcli_b_test(src: Slice[u8], unix: bool, want: Slice[u8]) -> bool:
	facets fuel
	var events: FixedArray[u32, 65536]=fixed_new()
	var bytes: FixedArray[u8, 131072]=fixed_new()
	var dst: FixedArray[u8, 131072]=fixed_new()
	var n=xcli_catalog(src:, unix:, edit events: events.as_mut_slice(), edit bytes: bytes.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(want.len))
	if n==-2 or n==-3:
		if want.len<4 or want.read_u32_le(0)!=1: return false
		n=xcli_catalog_error(src:, edit events: events.as_mut_slice(), edit bytes: bytes.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(want.len-4))
		return n==as_i64(want.len-4) and dst.as_slice().eq_at(0,want.tail(4))
	return n==as_i64(want.len) and dst.as_slice().eq_at(0,want)
''']
    cursor=0
    for i,(name,unix,at,n,size) in enumerate(rows):
        assert cursor==at
        src=payload[at:at+n]
        cursor+=n+size
        want=payload[at+n:cursor]
        tests.extend([f'pub fn test_xcli_build_{i}() -> bool:', '\tfacets fuel',
            f'\treturn xcli_b_test(src: {lit(src)}, unix: {str(unix).lower()}, want: {lit(want)})'])
    assert cursor==len(payload)
    return '\n'.join(tests)+'\n'
