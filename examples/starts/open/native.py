"""Local native toolchain and small, strict little-endian Mach-O reader."""
import hashlib, os, re, struct, subprocess, tempfile
from pathlib import Path
from lang import Compiler, Error
ROOT=Path(__file__).resolve().parent
FLAGS=['-O2','-fno-stack-protector','-fno-builtin','-fno-unwind-tables','-fno-asynchronous-unwind-tables','-fno-optimize-sibling-calls','-ffreestanding','-arch','arm64']

def run(cmd):
    p=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    if p.returncode: raise Error('tool failed: '+ ' '.join(map(str,cmd))+'\n'+p.stderr)
    return p.stdout

def identity(source):
    h=hashlib.sha256()
    for name in ('lang.py','native.py','build.py','check.py'):
        h.update(name.encode()+b'\0'+(ROOT/name).read_bytes())
    h.update(source); h.update(repr(FLAGS).encode()); h.update(run(['clang','--version']).encode())
    return b'SPRIG1:'+h.hexdigest().encode()+b'\0'

def build(src,dest):
    raw=Path(src).read_bytes()
    try: c,fs=Compiler(raw.decode('utf8')).compile()
    except UnicodeError: raise Error('source must be UTF-8')
    proof=identity(raw)
    c+='\n__attribute__((used,section("__DATA,__sprig"))) const char sprig_proof_'+proof[7:71].decode()+'[] = '+repr(proof[:-1].decode()).replace("'",'"').replace('\\x00','\\0')+';\n'
    with tempfile.TemporaryDirectory(prefix='.sprig-',dir=ROOT) as td:
        d=Path(td); (d/'unit.c').write_text(c)
        run(['clang',*FLAGS,'-S',str(d/'unit.c'),'-o',str(d/'unit.s')])
        asm=(d/'unit.s').read_text()
        # Put an externally named zero-size boundary at each actual function end.
        # clang's .cfi_endproc is disabled by our flags; the End function marker is stable.
        lines=asm.splitlines(); result=[]; current=None; ends=[]
        for line in lines:
            m=re.match(r'^_([A-Za-z_][A-Za-z_0-9]*):',line)
            if m and m.group(1) in {f.name for f in fs}: current=m.group(1)
            if 'End function' in line and current:
                end='__sprig_end_'+current
                result.extend(['.globl '+end,end+':']); ends.append(current); current=None
            result.append(line)
        if set(ends)!={f.name for f in fs}: raise Error('unsupported clang assembly boundary format')
        (d/'unit.s').write_text('\n'.join(result)+'\n')
        run(['clang','-arch','arm64','-c',str(d/'unit.s'),'-o',str(d/'unit.o')])
        data=(d/'unit.o').read_bytes()
        obj=Mach(data)
        if any(s['name'] and (s['type'] & 0x0e)==0 for s in obj.symbols): raise Error('unexpected external native dependency')
        for f in fs:
            if '_'+f.name not in obj.syms or '__sprig_end_'+f.name not in obj.syms: raise Error('missing native function boundary')
        # Atomic publication; invalid input never creates a fresh destination.
        target=Path(dest)
        with tempfile.NamedTemporaryFile(dir=target.parent,prefix='.sprig-',delete=False) as out:
            tmp=Path(out.name); out.write(data)
        try: os.replace(tmp,target)
        finally:
            if tmp.exists(): tmp.unlink()
    return fs

class Mach:
    def __init__(self,data):
        self.data=data; self.sections=[]; self.syms={}; self.symbols=[]
        if len(data)<32: raise Error('truncated Mach-O')
        magic,cpu,sub,kind,ncmd,size,flags,res=struct.unpack_from('<8I',data)
        if magic!=0xfeedfacf or cpu!=0x100000c or kind not in (1,2): raise Error('only thin arm64 Mach-O objects/executables supported')
        self.kind=kind; p=32; symtab=None
        if p+size>len(data): raise Error('truncated load commands')
        for _ in range(ncmd):
            cmd,n=struct.unpack_from('<II',data,p)
            if n<8 or p+n>32+size: raise Error('bad load command')
            if cmd==0x19:
                count=struct.unpack_from('<I',data,p+64)[0]
                if 72+80*count>n: raise Error('bad segment')
                for i in range(count):
                    q=p+72+80*i
                    name,seg,addr,length,off,align,reloff,nrel,sflags,r1,r2,r3=struct.unpack_from('<16s16sQQ8I',data,q)
                    self.sections.append(dict(name=name.rstrip(b'\0').decode(),seg=seg.rstrip(b'\0').decode(),addr=addr,size=length,off=off,reloff=reloff,nrel=nrel))
            if cmd==2: symtab=struct.unpack_from('<4I',data,p+8)
            p+=n
        if not symtab: raise Error('unstripped symbol table required')
        so,ns,st,ss=symtab
        if so+ns*16>len(data) or st+ss>len(data): raise Error('bad symbol table')
        for i in range(ns):
            ix,t,sect,desc,val=struct.unpack_from('<IBBHQ',data,so+i*16)
            if ix>=ss: raise Error('bad symbol name')
            end=data.find(b'\0',st+ix,st+ss)
            if end<0: raise Error('unterminated symbol')
            name=data[st+ix:end].decode('utf8'); s=dict(name=name,type=t,sect=sect,value=val)
            self.symbols.append(s)
            if name in self.syms: raise Error('ambiguous duplicate symbol '+name)
            self.syms[name]=s
    def section(self,name):
        found=[s for s in self.sections if s['name']==name]
        if len(found)!=1: raise Error('missing/ambiguous section '+name)
        return found[0]
    def bytes(self,sec,addr,n):
        i=addr-sec['addr']; off=sec['off']+i
        if i<0 or i+n>sec['size'] or off+n>len(self.data): raise Error('code outside section')
        return self.data[off:off+n]
    def relocs(self,sec):
        out=[]
        if sec['reloff']+8*sec['nrel']>len(self.data): raise Error('truncated relocations')
        for i in range(sec['nrel']):
            addr,bits=struct.unpack_from('<II',self.data,sec['reloff']+i*8)
            symbol=bits&0xffffff; pcrel=(bits>>24)&1; length=(bits>>25)&3; ext=(bits>>27)&1; typ=bits>>28
            if not(ext and pcrel and length==2 and typ==2) or symbol>=len(self.symbols): raise Error('unsupported relocation; fail closed')
            out.append((addr,self.symbols[symbol]['name']))
        return out
