"""Small source-to-opcode check, independent of C emission and rebuild bytes."""
import struct
from lang import Parser, Error


def sites(source):
    result={}
    for f in Parser(source).parse():
        env=dict(f.args)
        def expr(a):
            k=a[0]
            if k=='name': return env[a[1]]
            if k=='num': return 'u64'
            if k=='un':
                t=expr(a[2])
                if a[1]=='~': result[(f.name,a[3])]=('not',t)
                return t
            if k=='bin':
                t=expr(a[2]); expr(a[3])
                if a[1] in ('&','|','^'):
                    result[(f.name,a[4])]=({'&':'and','|':'orr','^':'eor'}[a[1]],t)
                return t
            if k in ('slice','index'):
                t=expr(a[1]); expr(a[2])
                if k=='slice': expr(a[3]); return t
                return 'u64'
            if k=='call':
                for x in a[2]: expr(x)
                return 'v2' if a[1][1] in ('vec','vload') else 'u64'
            raise Error('unsupported meaning expression')
        def block(ss):
            saved=env.copy()
            for s in ss:
                k=s[0]
                if k=='var': env[s[1]]=expr(s[3])
                elif k=='set': expr(s[1]); expr(s[2])
                elif k in ('return','expr'): expr(s[1])
                elif k in ('if','while'):
                    expr(s[1]); block(s[2]); block(s[3])
                elif k=='insn':
                    for a in s[2]: expr(a)
                    if s[1] in ('and','orr','eor','bic'):
                        result[(f.name,s[3])]=(s[1],'u64')
            env.clear(); env.update(saved)
        block(f.body)
    return result


def verify(source,mach):
    expected=sites(source); text=mach.section('__text'); seen=set()
    for name,sym in mach.syms.items():
        if not name.startswith('__sprig_op_'): continue
        stem,number,_=name[len('__sprig_op_'):].rsplit('_',2)
        # Other source units have distinct function names.
        if '_'+stem not in mach.syms: raise Error('orphan bitwise site')
        key=(stem,int(number))
        if stem not in {f for f,_ in expected}: continue
        if key not in expected: raise Error('unexpected bitwise site '+name)
        op,t=expected[key]; addr=sym['value']
        if (sym['sect']!=mach.sections.index(text)+1 or addr%4 or
            not mach.syms['_'+stem]['value']<=addr<mach.syms['__sprig_end_'+stem]['value']):
            raise Error('bitwise site outside function')
        w=struct.unpack('<I',mach.bytes(text,addr,4))[0]
        # Exact instruction classes; only the operand register fields may vary.
        if t=='v2':
            base={'and':0x4e201c00,'orr':0x4ea01c00,'eor':0x6e201c00,
                  'not':0x6e205800}.get(op)
            mask=0x3ff if op=='not' else 0x1f03ff
        else:
            base={'and':0x8a000000,'orr':0xaa000000,'eor':0xca000000,
                  'bic':0x8a200000,'not':0xaa2003e0}.get(op)
            mask=0x1f001f if op=='not' else 0x1f03ff
        if base is None or w & ~mask != base:
            raise Error('source bitwise meaning mismatch at '+name+' (%s %s)'%(t,op))
        seen.add(key)
    if seen!=set(expected):
        raise Error('missing source bitwise sites (possibly optimized unreachable code): '+str(sorted(set(expected)-seen)))
    return len(seen)
