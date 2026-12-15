"""Compare the generated C ABI with every committed Rust result."""
import ctypes as c
import pathlib,subprocess,sys,os,struct
class Loan(c.Structure):
    _fields_=[('ptr',c.c_void_p),('length',c.c_uint32)]
def replay(raw,omit=()):
    suffix='-dynamiclib' if sys.platform=='darwin' else '-shared'
    subprocess.run(['cc',suffix,'-fPIC','-ffp-contract=off','abi/nav.c','abi/types.c','-lm','-o','probe.so'],check=True)
    native=c.CDLL(str(pathlib.Path('probe.so').resolve())).laser_cl_warnings_navigation
    failed=0
    for j,line in enumerate(raw.splitlines()):
        op,w,t,r,d=line.split('\t')
        if int(op) in omit:continue
        w,t,r,d=map(bytes.fromhex,(w,t,r,d))
        a,b=c.create_string_buffer(w),c.create_string_buffer(t)
        x,y=c.create_string_buffer(len(d)+1),c.create_string_buffer(len(r)+1)
        n=c.c_uint32()
        status=native(Loan(c.addressof(a),len(w)//4),Loan(c.addressof(b),len(t)),int(op),Loan(c.addressof(x),len(d)),Loan(c.addressof(y),len(r)//4),c.byref(n))
        if status or n.value*36!=len(r) or x.raw[:-1]!=d or y.raw[:-1]!=r:
            failed+=1
            if failed<10:
                print('FAIL',j,op,status,n.value,len(r)//36,d[:38],x.raw[:38],r[:36].hex(),y.raw[:36].hex())
                if d!=x.raw[:-1]:
                    for k,pair in enumerate(zip(d,x.raw)):
                        if pair[0]!=pair[1]:
                            print('at',k,d[k:k+60],x.raw[k:k+60]);break
    print('failed',failed)
    if failed:sys.exit(1)
if __name__=='__main__':replay(pathlib.Path(sys.argv[1]).read_text(),list(map(int,sys.argv[2:])))
