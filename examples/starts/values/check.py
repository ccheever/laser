#!/usr/bin/env python3
"""Fail-closed linked instruction correspondence checker, not a semantic proof."""
import sys, struct, pathlib, tempfile, hashlib
from build import build, Compiler, Error

class Mach:
    def __init__(self,path):
        self.data=pathlib.Path(path).read_bytes(); d=self.data
        def get(fmt,off):
            size=struct.calcsize(fmt)
            if off<0 or off+size>len(d): raise Error('truncated Mach-O')
            return struct.unpack_from(fmt,d,off)
        magic,cpu,sub,typ,ncmd,cmdsize,flags,res=get('<8I',0)
        if magic!=0xfeedfacf or cpu!=0x100000c or typ not in (1,2): raise Error('expected thin arm64 Mach-O object or executable')
        self.typ=typ; self.sections=[]; self.symbols={}; self.allsyms=[]; tab=None; pos=32
        if ncmd>10000 or 32+cmdsize>len(d): raise Error('invalid load command table')
        for _ in range(ncmd):
            cmd,size=get('<II',pos)
            if size<8 or pos+size>32+cmdsize: raise Error('invalid load command')
            if cmd==0x19:
                if size<72: raise Error('short segment')
                fields=get('<II16sQQQQiiII',pos); ns=fields[-2]
                if 72+80*ns>size: raise Error('invalid section table')
                for j in range(ns):
                    sec=get('<16s16sQQIIIIIIII',pos+72+j*80)
                    sn,sg,addr,length,offset,align,rel,nrel,fl,*_=sec
                    if offset+length>len(d) and length and (fl&255)!=1: raise Error('section outside file')
                    self.sections.append({'name':sn.rstrip(b'\0'),'seg':sg.rstrip(b'\0'),'addr':addr,'size':length,'off':offset,'rel':rel,'nrel':nrel,'flags':fl})
            if cmd==2:
                if size!=24 or tab is not None: raise Error('invalid symbol table command')
                tab=get('<6I',pos)[2:]
            pos+=size
        if pos!=32+cmdsize or tab is None: raise Error('missing symbol table')
        so,ns,st,ss=tab
        if ns>1000000 or so+16*ns>len(d) or st+ss>len(d): raise Error('invalid symbol table bounds')
        for i in range(ns):
            idx,kind,sect,desc,val=get('<IBBHQ',so+16*i)
            if idx>=ss: raise Error('invalid symbol string')
            end=d.find(b'\0',st+idx,st+ss)
            if end<0: raise Error('unterminated symbol')
            symbol={'name':d[st+idx:end].decode('ascii'),'kind':kind,'sect':sect,'value':val}
            self.allsyms.append(symbol)
            if kind&0xe==0xe and not kind&0xe0:
                if symbol['name'] in self.symbols: raise Error('duplicate defined symbol')
                self.symbols[symbol['name']]=symbol
    def text(self,symbol,size):
        i=symbol['sect']
        if not 1<=i<=len(self.sections): raise Error('symbol has invalid section')
        sec=self.sections[i-1]
        if sec['name']!=b'__text' or sec['seg']!=b'__TEXT': raise Error('function is outside __TEXT,__text')
        delta=symbol['value']-sec['addr']
        if delta<0 or delta+size>sec['size'] or symbol['value']%4: raise Error('function exceeds text section')
        off=sec['off']+delta
        return bytearray(self.data[off:off+size]),sec,delta,off

def verify(source,exe):
    names=Compiler(pathlib.Path(source).read_text()).funcs
    with tempfile.TemporaryDirectory(prefix='relation-check-') as tmp:
        obj=pathlib.Path(tmp)/'fresh.o'; build(source,obj); a=Mach(obj); b=Mach(exe)
        if b.typ!=2: raise Error('destination is not a linked executable')
        total=0; calls=0
        for name in names:
            key='_'+name
            if key not in a.symbols or key not in b.symbols: raise Error('missing public symbol '+key)
            sa=a.symbols[key]; sb=b.symbols[key]; sec=a.sections[sa['sect']-1]
            ends=[s['value'] for s in a.symbols.values() if s['sect']==sa['sect'] and s['value']>sa['value']]
            end=min(ends) if ends else sec['addr']+sec['size']; size=end-sa['value']
            if size<=0 or size%4: raise Error('invalid function extent')
            ac,sec,delta,_=a.text(sa,size); bc,_,_,_=b.text(sb,size)
            used=set()
            if sec['rel']+8*sec['nrel']>len(a.data): raise Error('relocations outside file')
            for i in range(sec['nrel']):
                loc,info=struct.unpack_from('<iI',a.data,sec['rel']+8*i)
                if not delta<=loc<delta+size: continue
                at=loc-delta
                if at%4 or at+4>size or at in used: raise Error('invalid relocation location')
                used.add(at)
                symbol=info&0xffffff; pcrel=(info>>24)&1; width=(info>>25)&3; ext=(info>>27)&1; kind=info>>28
                if (kind,pcrel,width,ext)!=(2,1,2,1) or symbol>=len(a.allsyms): raise Error('unsupported relocation')
                target=a.allsyms[symbol]['name']
                if target not in ['_'+x for x in names] or target not in b.symbols: raise Error('call outside compiled source')
                x=struct.unpack_from('<I',ac,at)[0]; y=struct.unpack_from('<I',bc,at)[0]
                if x&0x7c000000!=0x14000000 or (x&0xfc000000)!=(y&0xfc000000): raise Error('branch encoding mismatch')
                imm=x&0x3ffffff
                if imm: raise Error('nonzero branch addend unsupported')
                disp=y&0x3ffffff
                if disp&(1<<25): disp-=1<<26
                if sb['value']+at+4*disp!=b.symbols[target]['value']: raise Error('incorrect linked call destination')
                ac[at:at+4]=bc[at:at+4]; calls+=1
            if ac!=bc:
                at=next(i for i,(x,y) in enumerate(zip(ac,bc)) if x!=y)
                raise Error(f'{name}: linked instruction mismatch at +0x{at:x}')
            total+=size
        return len(names),total,calls
if __name__=='__main__':
    try:
        if len(sys.argv)!=3: raise Error('usage: python3 -B check.py source.src linked-executable')
        n,size,calls=verify(sys.argv[1],sys.argv[2]); digest=hashlib.sha256(pathlib.Path(sys.argv[1]).read_bytes()).hexdigest()[:16]
        print(f'checked {n} functions, {size} instruction bytes, {calls} call destinations; source {digest}')
    except (Error,OSError,ValueError,struct.error,UnicodeError) as e: print('check: '+str(e),file=sys.stderr); sys.exit(1)
