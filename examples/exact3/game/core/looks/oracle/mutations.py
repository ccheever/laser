from pathlib import Path
import subprocess, re
here=Path(__file__).parent
group=here.parent
spec={
    'declaration':('declaration',[
        ('x.id!=y.id','false'),
        ('kind!=11 and kind!=12','kind!=11 or kind!=12'),
        ('dst[at]=46','dst[at]=47'),
        ('var member=false','var member=true'),
    ]),
    'lifecycle':('lifecycle',[
        ('stamp.epoch=epoch','stamp.epoch=0'),
        ('mark.epoch!=epoch','mark.epoch==epoch'),
        ('if right_matches: owner=right','if right_matches: owner=left'),
        ('if late: return 0','if late: return 1'),
        ('life.changed=serial','life.changed=born'),
    ]),
    'directory':('directory',[
        ('tail>18446744073709551615-s[3]', 'tail>=18446744073709551615-s[3]'),
        ('s[3]+(n-1)', 's[3]+n'),
        ('additional<=limit-count', 'additional<limit-count'),
        ('if s[2]==18446744073709551615: return 8', 'if false: return 8'),
        ('at+1==n', 'at+2==n'),
        ('s[1]-s[1]/2', 's[1]/2'),
        ('if cmp==0 and more:', 'if false:'),
        ('s[6]=s[6]+as_u64(held.len)', 's[6]=s[6]+1'),
    ]),
    'log_window':('log',[
        ('since>18446744073709551613', 'since>=18446744073709551613'),
        ('if since<emptied:', 'if since<=emptied:'),
        ('var discard=event<=bound', 'var discard=event<bound'),
        ('discard=next.value<bound', 'discard=next.value<=bound'),
        ('p.first=mid+1', 'p.first=mid'),
    ]),
    'restarts':('observer',[
        ('s[at]>s[2]', 's[at]>=s[2]'),
        ('if slot==15: slot=at', 'slot=at'),
        ('if s[at+1]==2: return 2', 'if s[at+1]==2: continue'),
        ('s[5]=s[slot+2]', 's[5]=0'),
        ('not present or arg<s[3]', 'arg<s[3]'),
        ('tag==0 or s[at+2]<s[15]', 's[at+2]<s[15]'),
        ('s[5]<tick','s[5]>tick'),
        ('s[at]<=s[3]','s[at]<s[3]'),
        ('s[last+1]=2','s[last+1]=s[last+1]'),
        ('arg<s[3]','arg<=s[3]'),
        ('s[at]<=arg','s[at]<arg'),
        ('s[4]==2','s[4]==9'),
        ('s[3]=s[1]','s[3]=s[2]'),
        ('if op!=3: return 0','if op==7: return 0'),
    ]),
    'name_work':('names',[
        ('if cmp<=0: base=mid','if cmp<0: base=mid'),
        ('s[at+2]=value','s[at+2]=value+1'),
        ('s[3]=s[3]+charge','s[3]=s[3]+charge+1'),
        ('if s[4]==1:', 'if s[4]==8:'),
        ('s[3]=s[3]+as_u64(remaining)','s[3]=s[3]+0'),
        ('or not gd_utf8(name)','or false'),
        ('s[2]=s[2]+h.cost','s[2]=s[2]+0'),
        ('if h.cost>18446744073709551615-s[2]:','if false:'),
    ]),
    'limit':('limit',[
        ('magnitude>9007199254740991','magnitude>=9007199254740991'),
        ('cap=4096','cap=4097'),('cap=256','cap=255'),
        ('bytes[pos]>1: return 2','bytes[pos]>2: return 2'),
        ('r.node=node','r.node=0'),
        ('if pos!=bytes.len: r.unit_code=2','if pos!=bytes.len: r.unit_code=4'),
    ])
}
spec.update({
    'decisions':('ordinal',[('length>key.len-8','length>key.len-6'),('key[4+i]!=channel[i]','key[4+i]==channel[i]')]),
    'tracks':('track',[
        ('if bits!=0: delta=delta+1','if bits==0: delta=delta+1'),
        ('delta>18446744073709551615-start','delta>=18446744073709551615-start'),
        ('full: precise','full: false'),('if fault==2 and ticks==0','if fault==4 and ticks==0'),
        ('target:, ticks:, fault: 0','target:, ticks: 0, fault: 0'),('if not finite and fault!=3','if not finite and fault==3'),
        ('return gc_sampling_exact_colour(a: value, b: goal, t:)','return goal')
    ]),
    'rows':('hints',[
        ('if row.born!=change.born','if row.born==change.born'),
        ('if change.key.look!=look','if change.key.look==look'),
        ('GC_LOOKS_EVENT+4]<=since','GC_LOOKS_EVENT+4]<since'),
        ('count: s.live','count: 0')
    ]),
    'transaction':('hints',[
        ('if kind==3:', 'if kind==9:'),
        ('s.serial=s.serial+1','s.serial=s.serial+2'),
        ('if remove: return 1','if remove: return 4'),
        ('log[base+5]=edits[at+4]','log[base+5]=2')
    ]),
    'proof':('proof',[
        ('s.emptied=s.serial','s.emptied=0'),
        ('ar.before!=br.before','false'),
        ('first[at+j]!=second[at+j]','false'),
        ('a.emptied!=b.emptied','false')
    ]),
    'publish':('projection',[
        ('result.born=data[result.slot*stride+offset]','result.born=serial'),('result.born=serial','result.born=1'),
        ('if requested!=published','if requested==published'),
        ('since=serial-2','since=serial-1'),
        ('value: as_u64(slot)','value: as_u64(slot+1)'),
        ('or a.declaration.shape!=b.declaration.shape','or false'),
        ('src: b"], refusal: None, born: "','src: b"], born: "')
    ])
})

def mutate(laser,work,replay):
    refused={}
    for file,(prefix,edits) in spec.items():
        body=(group/(file+'.lsrk')).read_text()
        glue=''
        if file in ('decisions','tracks','rows','transaction','publish','proof'):
            glue=(group.parent/'types.lsrk').read_text()
            if file=='tracks': glue+=(group.parent/'motion/sampling.lsrk').read_text()
            if file in ('rows','transaction','proof','publish'):
                for src in ['decisions','rows','transaction','proof','name_work','limit']:
                    if src!=file: glue+=(group/(src+'.lsrk')).read_text()
                if file!='publish': glue+=(here/'row_tests.lsrk').read_text()
        if file!='restarts': glue+=(group.parent/'vendor/game/data/text.lsrk').read_text()
        if file=='name_work': body+=(here/'name_tests.lsrk').read_text().split('pub fn test_')[0]
        tests=[test for test in re.split(r'(?=^pub fn test_gc_looks_)',replay,flags=re.M)
               if test.startswith('pub fn test_gc_looks_'+prefix)]
        tests=[re.split(r'\n(?=\S)',test)[0]+'\n' for test in tests]
        if file in ('directory','log_window'):
            dependency='name_work' if file=='directory' else 'decisions'
            glue+=(group/(dependency+'.lsrk')).read_text()
            tests.append((here/('edges_'+file+'.lsrk')).read_text())
        if file in ('lifecycle','declaration'): tests.append((here/('edges_'+file+'.lsrk')).read_text())
        if file=='restarts': glue+=(here/'edges_restarts.lsrk').read_text()
        if file=='proof': glue+=(here/'proof_tests.lsrk').read_text().split('pub fn test_gc_looks_proof')[0]
        if file=='publish': glue+=re.search(r'^const GC_LOOKS_HUD: .*$',replay,re.M)[0]+'\n'
        assert tests,file
        refused[file]=[]
        for n,(old,new) in enumerate(edits):
            assert old in body,old
            path=work/'mutant.lsrk'
            path.write_text(glue+'\n'+body.replace(old,new)+'\n'+'\n'.join(tests))
            p=subprocess.run([laser,'test',path.name],cwd=work,text=True,capture_output=True)
            msg=p.stdout+p.stderr
            (work/f'{file}{n}.log').write_text(msg)
            if not (p.returncode and 'FAIL' in msg and '3-arm parity' in msg):
                raise ValueError((file,old,msg[-1000:]))
            refused[file].append([old,new])
            print('refused',file,n,flush=True)
    # Exercise ProbeScene against independent faults in the Frames charge
    # and the Looks edit. Also check the fixture's own two fault switches.
    library=(work/'replay_lib.lsrk').read_text()
    scene=(here/'incremental.lsrk').read_text()+'\n'+'\n'.join(re.findall(r'^pub fn test_gc_looks_scene_incremental_.*\n\t.*',replay,re.M))
    controls={
        'scene_production':[
            ('if delta>18446744073709551615-current: return 18446744073709551615',
             'if delta>18446744073709551615-current: return 0'),
            ('gc_looks_birth(epoch: s.epoch, prior: old.born)',
             'gc_looks_birth(epoch: s.serial+1, prior: old.born)')],
        'scene_fixture':[
            ('if checked and delta>', 'if not checked and delta>'),
            ('if seed: edits[6]=s.serial+1', 'if seed: edits[6]=s.epoch')],
    }
    for arm,edits in controls.items():
        refused[arm]=[]
        for n,(old,new) in enumerate(edits):
            lib,tests=library,scene
            if arm=='scene_production':
                assert lib.count(old)==1,old
                lib=lib.replace(old,new)
            else:
                assert tests.count(old)==1,old
                tests=tests.replace(old,new)
            path=work/'mutant.lsrk'
            path.write_text(lib+(here/'row_tests.lsrk').read_text()+tests)
            p=subprocess.run([laser,'test',path.name],cwd=work,text=True,capture_output=True)
            msg=p.stdout+p.stderr
            (work/f'{arm}{n}.log').write_text(msg)
            assert p.returncode and 'FAIL test_gc_looks_scene_' in msg and '3-arm parity' in msg,msg[-800:]
            refused[arm].append([old,new])
            print('refused',arm,n,flush=True)
    return refused
