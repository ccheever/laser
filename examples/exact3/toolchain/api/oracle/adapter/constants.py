"""Materialize Rust const views from the built K library for this host."""
import ctypes as ct
import json
import platform

class Slice(ct.Structure):
    _fields_=[('ptr',ct.c_void_p),('len',ct.c_uint32)]

subprocess.run(['clang','-O3','-ffp-contract=off','-shared','-fPIC','tc.c','-o','constants.so'],check=True)
run_k=ct.CDLL('./constants.so').laser_tc_run
def query(op,value=None,**args):
    data=json.dumps(dict(op=op,value=value,**args)).encode()
    src=ct.create_string_buffer(data)
    mem=ct.create_string_buffer(65536)
    dst=ct.create_string_buffer(65536)
    n=ct.c_uint64()
    status=run_k(Slice(ct.addressof(src),len(data)),Slice(ct.addressof(mem),16384),
                 Slice(None,0),Slice(ct.addressof(dst),65536),ct.byref(n))
    assert status==0 and 0<n.value<=65537
    return dst.raw[:n.value-1].decode()

def array(strings):
    return '['+', '.join(json.dumps(s) for s in strings)+']'

def constant(code,name,value):
    start=code.index(' = ',code.index('pub const '+name))+3
    end=code.index(';\n',start)
    return code[:start]+value+code[end:]

tags=[query('tag-at',i) for i in range(8)]
profiles=[query('profile-at',i) for i in range(5)]
permissions=[json.loads(query('profile',v))[1] for v in profiles]
text=method(text,'tag',array(tags[:4])+'[self as usize]')
i=text.index('impl ArtifactTarget')
arms=['Self::Host(target)=>target.tag()']
for name,tag in zip(['IosArm64','IosSimArm64','AndroidArm64','Any'],tags[4:]):
    arms.append('Self::'+name+'=>'+json.dumps(tag))
text=text[:i]+method(text[i:],'tag','match self {'+', '.join(arms)+'}')
text=constant(text,'TARGET:',json.dumps(query('native',os=platform.system().lower(),arch=platform.machine())))
c=method(c,'as_str',array([query('status-at',i) for i in range(2)])+'[self as usize]')
r=method(r,'as_str',array(profiles)+'[self as usize]')
r=method(r,'permits_native_code_ota',array(permissions)+'[self as usize]')
rows=[]
for row in json.loads(query('inventory')):
    fields=[key+': '+('StabilityStatus::'+value.title() if key=='status' else json.dumps(value)) for key,value in row.items()]
    rows.append('StabilityRow{'+', '.join(fields)+'}')
r=constant(r,'STABILITY_INVENTORY','[\n'+',\n'.join(rows)+'\n]')
policy=json.loads(query('policy'))
values=[k+': '+('&'+array(v) if isinstance(v,list) else str(v)) for k,v in policy.items()]
r=constant(r,'BETA_OS_SUPPORT_POLICY','OsSupportPolicy{'+', '.join(values)+'}')
release.write_text(r)
cohort.write_text(c)
android=src/'android_sdk.rs'
android.write_text(constant(android.read_text(),'TARGET_SDK',query('sdk_version')))
