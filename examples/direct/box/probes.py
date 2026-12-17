"""@ref LLP 0048.002#revision-before-timing — distinguish fail stages."""
from pathlib import Path
import subprocess as sp
import sys
from run import HERE, run


def probes(work):
    laser=work/'build/release/laser'
    spec=HERE/'candidate.lsrk'
    scalar=(HERE/'scalar.lsrm').read_text()
    packed=(HERE/'packed.lsrm').read_text()
    word=(HERE/'word.lsrm').read_text()
    wide=(HERE/'sixteen.lsrm').read_text()

    def refuse(tag, listing, wanted, query=False):
        path=work/(tag+'.lsrm')
        path.write_text(listing)
        src=HERE/'helper.lsrk' if tag=='call' else spec
        args=['query','region',src,path,'--strict'] if query else [
            'test-region',src,path,'--replay',work/'inputs.cases','--exact-body',
            '--caller','downsample','--json']
        p=sp.run([laser,*args],capture_output=True,text=True)
        msg=p.stdout+p.stderr
        print(tag,msg[:148].strip())
        assert p.returncode and wanted in msg, tag

    refuse('call',packed.replace('ldp w5, w6, [x0], #8','bl pair'),
           'unsupported Arm64 instruction bl pair',True)
    refuse('neon',wide.replace('ldp w5, w6, [x0, #8]',
           'ldp q0, q1, [x0], #32\n    uaddlp v0.8h, v0.16b'),
           'unsupported Arm64 instruction uaddlp',True)
    refuse('clobber',word.replace('preserve x3','preserve x4'),'not preserved',True)
    refuse('early',word.replace('before_store counted','before_store remainder'),
           'can precede remainder',True)
    shifted=packed.replace('  bind w4=len(dst,4)\n','').replace(
        '    lsr w4, w4, #0\n','').replace('  start:', '  start:\n    lsr w4, w3, #2')
    refuse('count',shifted,'no finite streaming budget')
    # Return the unrolled blocks to ascending order and step the pointers
    # explicitly. Each block computes four independent outputs.
    start=wide.index('    ldp w5')
    last=wide.rindex('    ldp w5')
    end=wide.index('    subs x4')
    first=wide[last:end].replace('], #32',', #0]').replace('], #16',', #0]')
    bumps=''.join(f'    add x{i}, x{i}, #{n}\n' for i,n in enumerate([32,32,16]))
    refuse('forward',wide[:start]+first+wide[start:last]+bumps+wide[end:],
           'unsupported cursor formation')
    refuse('read',scalar.replace('w4, [x0, #1]','w4, [x0, #2]'),'byte range')
    refuse('round',scalar.replace('x4, x4, #2','x4, x4, #1'),', Pilot Int(')

    def verify(tag, s, n):
        p=work/(tag+'.lsrk')
        p.write_text(s)
        out=run(laser,'verify',p,'--explain')
        assert n+' sites Lean-certified' in out,out[:420]
        print(tag,n)
    verify('inline',spec.read_text().replace('  let full=dst.len+dst.len\n  if top.len!=full',
                                            '  if top.len!=dst.len+dst.len'),'9/10')
    helper=(HERE/'helper.lsrk').read_text()
    verify('extracted',helper,'8/9')
    verify('restated',helper.replace('requires bottom.len==top.len',
                                    'requires bottom.len==dst.len+dst.len'),'9/9')


if __name__=='__main__':
    probes(Path(sys.argv[1]).resolve())
