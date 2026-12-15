"""Cross-check full observations. A seeded defect needs an actual false test."""
import json,re,sys
import join,replay,native

def execute(root,work,laser,run,record,data):
    record['vectors']={}
    for line in data.splitlines():
        key=json.loads(line)[0]
        record['vectors'][key]=record['vectors'].get(key,0)+1
    record['owner_assertions']=native.check_owner(work,laser,data,run)
    labelled={'portable':replay.source(data),
              'admission':join.admission()+'\n'+replay.tests(data,['admit'])+'\n'+join.read('oracle/admission_private')}
    for name,source in labelled.items():
        path=work/(name+'_tests.lsrk')
        path.write_text(source)
        result=json.loads(run([laser,'test',path,'--json'],rung=2))
        assert result['ok'] and result['passed']==source.count('pub fn test_apple_')
        assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
        record[name+'_tests']=result
        if name=='admission': continue
        source='\n'.join([join.read('types'),join.portable(),
            replay.tests(data,[k for k in record['vectors'] if k not in ('turn','admit')]),
            'pub fn test_apple_configuration'+join.read('oracle/private').split('pub fn test_apple_configuration')[1]])
        wasm=work/(name+'.wasm')
        path.write_text(source.replace('pub fn test_apple_', '@export_abi\npub fn test_apple_'))
        run([laser,'build',path,'--target=wasm32','--release','--lean','-o',wasm],rung=2)
        count=int(run(['node',root/'oracle/wasm.js',wasm],rung=2))
        assert count==source.count('pub fn test_apple_')
        record[name+'_wasm']=count
    record['seeds']=[]
    for family,before,after in [
        ('access','return flags | 2\n','return flags | 4\n'),
        ('create','if deferred: return 0','if deferred: return 1'),
        ('select','flags | 560','flags | 528'),
        ('grid','if not core_style_grid_valid(bits)','if core_style_grid_valid(bits)'),
        ('origin','if answer==2: return 8','if answer==1: return 8'),
        ('seek','if code==9:','if code==10:'),
        ('seek','pool:, kind: 4, cursor: 0','pool:, kind: 3, cursor: 0'),
        ('skip','return (flags & 32)==0','return (flags & 32)!=0'),
        ('revision','if array>last:', 'if array>=last:'),
        ('header','if live: return 1','if live: return 0'),
        ('name','index>=3 and index<13','index>3 and index<13'),
        ('turn','if row.seen==0:', 'if row.seen==1:'),
        ('admit','ins.op==35','ins.op==36')]:
        if family=='turn':
            source=join.read('types')+'\n'+join.read('identifiers')
        elif family=='admit':
            source=join.admission()
        else:
            source=join.read('types')+'\n'+join.portable()
        assert source.count(before)==1,(family,before)
        path=work/'seed.lsrk'
        path.write_text(source.replace(before,after)+'\n'+replay.tests(data,[family]))
        result=json.loads(run([laser,'test',path,'--json'],fail=True,rung=2))
        assert result['failed']>0
        record['seeds'].append(dict(group=family,before=before,after=after,failures=result['failed']))
