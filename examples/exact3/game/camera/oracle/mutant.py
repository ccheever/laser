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
def rows(name):
    for line in Path('oracle/'+name+'.tsv').read_text().splitlines():
        if line.strip(): yield list(map(int,line.split()))
status=Word()
assert not k.laser_cam_private(c.byref(status)) and status.value==0,status.value
for line in Path("oracle/digest.tsv").read_text().splitlines():
    n,expected=line.split()
    digest=c.c_uint64()
    assert not k.laser_cam_digest(Word(int(n)),c.byref(digest)) and digest.value==int(expected,16),n
for row in rows('rect'):
    a=(Word*6)(*row[:6])
    assert not k.laser_cam_rect(Slice(a),c.byref(status))
    assert status.value==row[-1] and list(a)==row[6:12]
state=(Word*200)()
for op,n,code,at,size,*data in rows('rigs'):
    if op==5: state=(Word*200)()
    dst=(Word*200)()
    args=(Word*50)(*data[:min(n,50)])
    p=(Word*max(n-50,0))(*data[50:n])
    assert not k.laser_cam_call(Slice(state),Slice(dst),Word(op),Slice(args),Slice(p),c.byref(status))
    assert status.value==code,(op,code,status.value)
    if code<100: state=dst
    for i,expected in enumerate(data[n:]):
        if dst[at+i]!=expected:
            numeric=at in (29,91) or (at==183 and i<15 and i!=10)
            arg=i>=2 and code in (111,114,115,117,119,150,151,152,153,154)
            assert (numeric or arg) and all(x&0x7fffffff>0x7f800000 for x in [expected,dst[at+i]])
for group,expected in json.loads((w/'traces.json').read_text()).items():
    with tempfile.TemporaryDirectory() as folder:
        os.environ['TRACE']=folder
        subprocess.run([w/'port'/group/'run','--test-threads=1','--quiet'],check=True,timeout=60)
        for name,(length,digest) in expected.items():
            file=Path(folder)/name
            assert file.stat().st_size==length and hashlib.sha256(file.read_bytes()).hexdigest()==digest,name

# Survivors must also pass the generated geometry comparisons.
subprocess.run([w/'generated'],check=True,timeout=180)
