"""Compare the vendorable C client with Apple's original entry and free."""
import ctypes as c
import hashlib,json,os,random,re,shutil,signal,subprocess,sys,tempfile
from pathlib import Path
sys.path.insert(0,'shared')
from publish import publish
from parity import test_file

LASER=os.environ['LASER']
VECTORS=Path('oracle/shared-vectors.json')
MAX=2**32-1
COMMANDS='bold italic code strike link heading bullet ordered task quote codeblock footnote figure indent outdent toggleTask newline unknown'.split()

def fixed():
    yield '**one** 🌱','','',MAX,0
    yield '**one** 🌱','','',2,4
    yield '🌱 day','bold','',3,6
    yield 'one','link','https://example.org',0,3
    yield 'x','heading','3',0,0
    yield 'x','unknown','',1,1
    for command in COMMANDS:
        yield '🐚 *x*\n- [x] y',command,'+0006' if command=='heading' else 'π🙂"\\\t',3,6
    for arg in ['0','1','6','7','+0000000005','+','-1','', '0000000000000003']:
        yield 'hello','heading',arg,4,2
    yield '','','',MAX,MAX
    yield '','bold','',0,0
    yield '~~~\nline\n~~~','bold','',5,5
    yield 'x\x00a🙂','link','line\nbreak',0,MAX
    yield '😀','italic','',MAX,1
    yield 'x','znonsense🌱','',1,1
    yield 'x'*210+'🌱','link','a'*192,0,23
    yield 'a\n'*120,'','unused',0,1
    for x in (0x7f,0x80,0x7ff,0x800,0xd7ff,0xe000,0xffff,0x10000,0x10ffff):
        yield 'a'+chr(x),'link',chr(x),0,1
    for b in [b'\x80',b'\xc1\xbf',b'\xc2',b'\xe0\x9f\xbf',b'\xed\xa0\x80',
              b'\xf0\x8f\xbf\xbf',b'\xf4\x90\x80\x80',b'\xf5',b'\xff',b'\xe2 \x80',b'\xf0\x90\xc0\x80']:
        yield b'abcdef'+b,'','',1,3
        yield 'x',b,'',0,0
        yield 'x','link',b,0,0
        yield 'hello','',b,MAX,0

def generated(n):
    rng=random.Random(20261216)
    items=['\n','𐐷','[a](π)','**x**','> ','\x60x\x60','1. ','\x00','_x_','[x]','💫','\r\n','汉','# ','x','---']
    for i in range(n):
        text=''.join(rng.choices(items,k=rng.randrange(12)))+str(i)
        size=len(text.encode('utf-16-le'))//2
        x,y=sorted([rng.randrange(size+1),rng.randrange(size+1)])
        name=rng.choice(COMMANDS+['']*6)
        if not name and i%2:x=MAX
        arg=str(i%9) if name=='heading' else 'π("x")\n'+str(i)
        yield text,name,arg,x,y

def bind(lib,stock=False):
    obj=c.CDLL(str(lib))
    fn=obj.exact_mac_markdown if stock else obj.md_client
    release=obj.exact_mac_markdown_free if stock else obj.md_client_free
    fn.restype=c.c_void_p
    fn.argtypes=[c.c_char_p,c.c_size_t,c.c_uint32,c.c_uint32,c.c_char_p,c.c_char_p]+([] if stock else [c.c_uint32])
    release.argtypes=[c.c_void_p]
    release.restype=None
    def call(row,limit=MAX):
        s,name,arg=[b if isinstance(b,bytes) else b.encode() for b in row[:3]]
        ptr=fn(s,len(s),*row[3:],name,arg,*([] if stock else [limit]))
        if not ptr:return None
        try:return c.string_at(ptr).decode()
        finally:release(ptr)
    if not stock:
        rc=obj.md_client_owner()
        if rc:raise ValueError('output transfer check',rc)
    return call

def run(*cmd):
    return subprocess.check_output(list(map(str,cmd)),text=True,stderr=subprocess.STDOUT)

def build(d):
    publish(d)
    log=run(LASER,'build',d/'markdown.lsrk','--target=native64','--release','--lean',
            '--emit-abi',d,'--static-lib',d/'libwire.a')
    run('clang','-std=c11','-O1','-fPIC','-shared','oracle/shared_client.c','-I',d,d/'libwire.a','-o',d/'bridge.so')
    return log

def rust(d):
    src=Path(os.environ['RUST_TREE']).resolve()
    run('rustc','--edition','2021','-O','--crate-name','exact_markdown','--crate-type','rlib',
        src/'markdown/src/lib.rs','-o',d/'libexact_markdown.rlib')
    run('rustc','--edition','2021','-O','--crate-name','apple_md','--crate-type','cdylib',
        src/'apple/src/mac_markdown.rs','--extern',f'exact_markdown={d}/libexact_markdown.rlib','-o',d/'apple.so')
    return bind(d/'apple.so',True)

def replay(d,mode):
    check=mode in ('check','record')
    if check:
        reference=rust(d)
        answers=[reference(row) for row in fixed()]
        if mode=='record':VECTORS.write_text(json.dumps(answers,ensure_ascii=False,indent=2)+'\n')
    saved=json.loads(VECTORS.read_text())
    if check and answers!=saved:raise ValueError('Apple vectors changed')
    log=build(d)
    signal.alarm(45)
    call=bind(d/'bridge.so')
    cases=list(fixed())
    if len(saved)!=len(cases):raise ValueError('missing vectors')
    limits=[MAX,1] if mode=='fast' else [MAX,1,2,7,16,31,128]
    for i,row in enumerate(cases):
        for limit in limits:
            got=call(row,limit)
            if got!=saved[i]:raise ValueError(i,limit,row,got,saved[i])
    print('matched',len(cases),'Apple vectors at',len(limits),'widths and one-time output transfer',flush=True)
    if not check:return
    n=4096
    for i,row in enumerate(generated(n)):
        want=reference(row)
        for width in [MAX,3+i%13]:
            got=call(row,width)
            if got!=want:raise ValueError(i,width,row,got,want)
    print('matched',n,'generated Apple calls at two widths',flush=True)
    signal.alarm(0)
    client=d/'client.lsrk'
    shutil.copyfile('oracle/shared_import.lsrk',client)
    passed=test_file(client)
    run(LASER,'build',client,'--target=wasm32','--release','--lean','-o',d/'client.wasm')
    run('node','oracle/shared_wasm.js',d/'client.wasm',passed)
    print('matched',passed,'imported K tests on native, sanitizer, Pilot and Wasm32',flush=True)
    files=['markdown.lsrk','markdown_core.lsrk','markdown_bridge.h']
    return dict(lean=re.search(r'LEAN (\d+/\d+)',log)[1],fixed=len(cases),widths=limits,
                generated=n,generated_widths=2,imports=passed,
                hashes={f:hashlib.sha256((d/f).read_bytes()).hexdigest() for f in files})

if __name__=='__main__':
    mode=sys.argv[1]
    if mode not in ('check','record','fast','full'):raise SystemExit('unknown mode')
    try:
        if mode in ('check','record'):
            d=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'markdown-shared'
            d.mkdir(parents=True,exist_ok=True)
            result=replay(d,mode)
            (d/'evidence.json').write_text(json.dumps(result,indent=2)+'\n')
        else:
            with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:replay(Path(tmp),mode)
    except subprocess.CalledProcessError as exc:
        print(exc.output[-1800:],file=sys.stderr)
        raise
