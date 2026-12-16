"""Check the candidate library against committed calls and the stock traces."""
import ctypes as c
import os,sys,subprocess,tempfile,json,hashlib
from pathlib import Path
w=Path(os.environ['CAM_REFERENCE'])
lib='libcamera.dylib' if sys.platform=='darwin' else 'libcamera.so'
var='DYLD_LIBRARY_PATH' if sys.platform=='darwin' else 'LD_LIBRARY_PATH'
os.environ[var]=os.getcwd()
link=['-dynamiclib','-Wl,-install_name,@rpath/'+lib] if sys.platform=='darwin' else ['-shared']
subprocess.run(['clang','-O0','-ffp-contract=off','-fPIC',*link,'abi/camera.c','-o',lib],check=True)
k=c.CDLL(str(Path.cwd()/lib))
Word=c.c_uint32
class Slice(c.Structure):
    _fields_=[('ptr',c.POINTER(Word)),('length',Word)]
    def __init__(self,a):
        super().__init__(a,len(a))
class MutSlice(c.Structure):
    _fields_=[('ptr',c.POINTER(c.c_uint8)),('length',Word)]
    def __init__(self,a):
        super().__init__(a,len(a))
def rows(name):
    for line in Path('oracle/'+name+'.tsv').read_text().splitlines():
        if line.strip(): yield list(map(int,line.split()))
status=Word()
def text(fields):
    # K renders the panic text from the refusal fields.
    buf=(c.c_uint8*512)()
    f=(Word*7)(*fields[:7])
    assert not k.laser_cam_message(Slice(f),Word(0),MutSlice(buf),c.byref(status))
    return bytes(buf[:status.value]).decode()
sys.path.insert(0,'oracle')
from replay import refusal
def text_part(fields,part):
    buf=(c.c_uint8*512)()
    f=(Word*7)(*fields[:7])
    assert not k.laser_cam_message(Slice(f),Word(part),MutSlice(buf),c.byref(status))
    return bytes(buf[:status.value]).decode()
def delivered(fields,expected):
    # K's typed arguments and texts equal what Rust built for delivery raised.
    f=(Word*7)(*fields[:7])
    words=(Word*18)()
    assert not k.laser_cam_arguments(Slice(f),Slice(words),c.byref(status))
    if not expected.startswith('Refusal {'):
        assert status.value==0xffffffff,expected
        return
    entries,texts=refusal(expected)
    assert status.value==len(entries) and list(words[:3*len(entries)])==[x for e in entries for x in e],expected
    got=[text_part(fields,2)]+[text_part(fields,1 if kind==1 else 3) for kind,_,_ in entries if kind in (1,4)]
    assert got==texts,(got,texts)
assert not k.laser_cam_private(c.byref(status)) and status.value==0,status.value
# The example exports: the 600-tick digest and its printed line.
final=[line.split() for line in Path('oracle/digest.tsv').read_text().splitlines()][-1]
assert final[0]=='600'
whole=c.c_uint64()
assert not k.laser_cam_camera_digest(c.byref(whole)) and whole.value==int(final[1],16)
line=(c.c_uint8*19)()
assert not k.laser_cam_print(MutSlice(line),c.byref(status)) and status.value==19
assert bytes(line)==('0x'+final[1]+'\n').encode()
assert not k.laser_cam_print(MutSlice((c.c_uint8*18)()),c.byref(status)) and status.value==0
for line in Path("oracle/digest.tsv").read_text().splitlines():
    n,expected=line.split()
    digest=c.c_uint64()
    assert not k.laser_cam_digest(Word(int(n)),c.byref(digest)) and digest.value==int(expected,16),n
errors=iter(Path('oracle/rect.errors').read_text().splitlines())
deliveries=iter(Path('oracle/rect.typed').read_text().splitlines())
for row in rows('rect'):
    a=(Word*6)(*row[:6])
    assert not k.laser_cam_rect(Slice(a),c.byref(status))
    assert status.value==row[-1] and list(a)==row[6:12]
    if row[-1]:
        fields=(Word*7)()
        assert not k.laser_cam_refusal(Word(100+row[-1]),Word(0),Word(0),Slice((Word*50)()),Slice((Word*200)()),Slice(fields),c.byref(status))
        assert text(list(fields))==next(errors)
        delivered(list(fields),next(deliveries))
errors=iter(Path('oracle/rigs.errors').read_text().splitlines())
deliveries=iter(Path('oracle/rigs.typed').read_text().splitlines())
state=(Word*200)()
for op,n,code,at,size,*data in rows('rigs'):
    if op==5: state=(Word*200)()
    dst=(Word*200)()
    args=(Word*50)(*data[:min(n,50)])
    p=(Word*max(n-50,0))(*data[50:n])
    assert not k.laser_cam_call(Slice(state),Slice(dst),Word(op),Slice(args),Slice(p),c.byref(status))
    assert status.value==code,(op,code,status.value)
    if code<100 or op<5: state=dst
    for i,expected in enumerate(data[n:]):
        if dst[at+i]!=expected:
            numeric=at in (29,91) or (at==183 and i<15 and i!=10)
            arg=i>=2 and code in (111,114,115,117,119,150,151,152,153,154)
            assert (numeric or arg) and all(x&0x7fffffff>0x7f800000 for x in [expected,dst[at+i]])
    if code>=100:
        assert text(list(dst)[183:])==next(errors),(op,code)
        delivered(list(dst)[183:],next(deliveries))
# The crate's own unit tests, including the private blend helper (op 9).
subprocess.run([w/'unit','--test-threads=1','--quiet'],check=True,timeout=120,stdout=subprocess.DEVNULL)
# Random rig trees: the candidate must reproduce the stock transcript.
fuzz=subprocess.run([w/'fuzz-port'],capture_output=True,timeout=300,env=dict(os.environ,CAM_FUZZ=os.environ.get('CAM_FUZZ','20000')))
assert fuzz.returncode==0 and fuzz.stdout==(w/'fuzz.out').read_bytes(),'fuzz transcript differs'
for group,expected in json.loads((w/'traces.json').read_text()).items():
    with tempfile.TemporaryDirectory() as folder:
        os.environ['TRACE']=folder
        subprocess.run([w/'port'/group/'run','--test-threads=1','--quiet'],check=True,timeout=60)
        for name,(length,digest) in expected.items():
            file=Path(folder)/name
            assert file.stat().st_size==length and hashlib.sha256(file.read_bytes()).hexdigest()==digest,name

for line in Path('oracle/text.tsv').read_text().splitlines():
    fields,expected=line.split('\t')
    assert text(list(map(int,fields.split())))==expected,fields
# Survivors must also pass the generated geometry comparisons.
subprocess.run([w/'generated'],check=True,timeout=180)
subprocess.run([w/'text'],check=True,timeout=300,stdout=subprocess.DEVNULL)
