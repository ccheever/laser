"""Independent source mutations. Each test invokes exactly one edited K function.
All original functions stay in the unit so called helpers remain unmodified."""
import json, os, re, struct, subprocess
from pathlib import Path

core = Path('core.lsrk').read_text()
probe = (Path(__file__).parent/'probe.lsrk').read_text()
with open('cases.bin','rb') as f:
    f.seek(3512*692)
    row=struct.unpack('<173I',f.read(692))
inputs=probe[probe.index('\tlet a='):probe.index('\tdst[0]')]
inputs+=probe[probe.index('\tlet u='):probe.index('\tlet written16')]
inputs=''.join(f'\tlet input{i}: u32={v}\n' for i,v in enumerate(row[2:5]))+inputs
inputs=re.sub(r'src\[(\d)\]',r'input\1',inputs)
names=[]
def definition(name):
    return re.search(r'^(?:pub )?fn '+name+r'\([^\n]*\n(?:\t[^\n]*\n)+',core,re.M)[0]

def suite(bad):
    src=core
    for line in probe.splitlines():
        match=re.search(r'\b(gm_(?!write_)\w+)\(',line)
        if not match or 'gm_probe' in line: continue
        name=match[1]
        if not bad: names.append(name)
        index=163 if name=='gm_keeps_bits' else int(re.search(r'(?:dst\[|written)(\d+)',line)[1])
        original=definition(name)
        header=original.splitlines()[0]
        ty=header.split('->')[1].strip(' :')
        start=match.start()
        stop=line.index(')',start)+1
        # Nested casts in the channel call are the only nested arguments.
        if name=='gm_channel': stop=line.rindex(')')
        invocation=re.sub(r'src\[(\d)\]',r'input\1',line[start:stop])
        variant=name+'_seed'
        # Replacing the body with a constant simulates dropping the calculation.
        values={'f32':'17.0','u8':'17','u32':'17','bool':'false' if row[index+5] else 'true',
                'GMV2':'GMV2(x: 17.0, y: 0.0)','GMV3':'GMV3(x: 17.0, y: 0.0, z: 0.0)',
                'GMQuat':'GMQuat(x: 17.0, y: 0.0, z: 0.0, w: 0.0)',
                'GMPose':'GMPose(t: GMV3(x: 17.0, y: 0.0, z: 0.0), q: gm_identity(), s: gm_v3_zero())'}
        body=header+'\n\treturn '+values[ty]+'\n' if bad else original
        src+='\n'+body.replace('fn '+name+'(', 'fn '+variant+'(')
        src+=f'\npub fn test_{name}() -> bool:\n'+inputs+'\tlet got='+invocation.replace(name,variant)+'\n'
        access={'GMV2':'got.x','GMV3':'got.x','GMQuat':'got.x','GMPose':'got.t.x','f32':'got'}
        read='f32_to_bits('+access[ty]+')' if ty in access else 'as_u32(got)'
        if ty=='bool': read='got'
        expected=str(bool(row[5+index])).lower() if ty=='bool' else str(row[5+index])
        src+=f'\treturn {read}=={expected}\n'
    spans='var spans: FixedArray[u32, 2]=fixed_new()\nspans[1]=1\n'
    buf='var dst: FixedArray[u8, 128]=fixed_new()\n'
    words='var words: FixedArray[u32, 2]=fixed_new()\n'
    variants=[
        ('gm_f32','u32_to_f64(x)','u32_to_f64(0)','return gm_f32(1)==1.0'),
        ('gm_u32','return 0xffffffff','return 0','return gm_u32(4294967296.0)==0xffffffff'),
        ('gm_select','if c:', 'if not c:', 'return gm_select(f: 1.0, t: 2.0, c: true)==2.0'),
        ('gm_min','b<a','b>a','return gm_min(a: 2.0, b: 1.0)==1.0'),
        ('gm_max','b>a','b<a','return gm_max(a: 2.0, b: 1.0)==2.0'),
        ('gm_near_scale','i<4','i<0','return f32_to_bits(gm_near_scale(f32_from_bits(0x3f7ffff8)))==0x3f800002'),
        ('gm_typed_length','size-%2','size-%1','let r=gm_typed_length(b"1i32")\nreturn r.size==2'),
        ('gm_typed','dst[pos]=text[i]','dst[pos]=0',buf+'let r=gm_typed(text: b"a=1u32", edit dst: dst.as_mut_slice())\nreturn r.size==4 and dst[0]==97'),
        ('gm_length','end-%start','end-%end',spans+'let r=gm_length(pool: b"a", spans: spans.as_slice())\nreturn r.size==1'),
        ('gm_joined','dst[pos]=pool[j]','dst[pos]=0',buf+spans+'let r=gm_joined(pool: b"a", spans: spans.as_slice(), edit dst: dst.as_mut_slice())\nreturn r.size==1 and dst[0]==97'),
        ('gm_shader_fns','pub fn gm_', 'pub fn xx_',buf+words+'let n=gm_shader_fns(s: b"fn a(x: u32) -> u32 { return x; }", defs: b"", edit stack: words.as_mut_slice(), edit dst: dst.as_mut_slice())\nreturn n>8 and dst[7]==103'),
        ('gm_shape','fields=3','fields=2','let r=gm_shape(10)\nreturn r.fields==3'),
        ('gm_field','name: 31','name: 32','let r=gm_field(kind: 10, tag: 1)\nreturn r.name==31'),
        ('gm_about','tag==1 or tag==2','tag==2','let r=gm_about(kind: 10, tag: 1)\nreturn r.has_default'),
        ('gm_default_bytes','words[3]=0x3f800000','words[3]=0',buf+'let r=gm_default_bytes(tag: 1, edit dst: dst.as_mut_slice())\nreturn r.at==16 and dst[15]==63'),
        ('gm_encode','as_u64(words[i])','as_u64(0)',buf+words+'words[0]=1\nlet r=gm_encode(kind: 2, words: words.as_slice(), edit dst: dst.as_mut_slice())\nreturn r.at==8 and dst[0]==1'),
        ('gm_decode','src.len&0xfffffffc','src.len',words+'let r=gm_decode(kind: 2, src: b"abcde", edit words: words.as_mut_slice())\nreturn r.status==1 and r.at==4'),
    ]
    for suffix,ty,count in [('f32','f32',1),('u8','u8',1),('q','f32',4),('pose','f32',10)]:
        name='gm_array_'+suffix
        old='return true' if count==1 else 'return gm_rotated_array(edit a:, b:, t:, stride: '+str(count)+')'
        call=f'var a: FixedArray[{ty}, {count}]=fixed_new()\nvar b: FixedArray[{ty}, {count}]=fixed_new()\nreturn {name}(edit a: a.as_mut_slice(), b: b.as_slice(), t: 0.0)'
        variants.append((name,old,'return false',call))
    for name,old,new,call in variants:
        original=definition(name)
        assert old in original
        if not bad: names.append(name)
        edited=original.replace(old,new) if bad else original
        variant=name+'_seed'
        src+='\n'+edited.replace('fn '+name+'(', 'fn '+variant+'(')
        src+=f'\npub fn test_{name}() -> bool:\n\t'+call.replace(name+'(',variant+'(').replace('\n','\n\t')+'\n'
    return src

def check(src,failures,tag):
    path=Path('mutation.lsrk')
    path.write_text(src)
    p=subprocess.run([os.environ['LASER'],'test',str(path),'--target=native64','--json'],capture_output=True,text=True)
    print(tag,p.stdout.strip(),p.stderr[:1000],flush=True)
    result=json.loads(p.stdout)
    assert result['failed']==failures and result['passed']+failures==len(names)
    assert p.returncode==(1 if failures else 0)

check(suite(False),0,'control')
check(suite(True),len(names),'mutants')
Path('mutations.json').write_text(json.dumps(names))
