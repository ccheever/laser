import json, re, shutil, sys
from pathlib import Path
from recovery import literal
from group_runner import work,repo,rust,oracle,run,evidence

def observe_walk():
    src=rust/'contract/cli/src/sources'
    h=(src/'helpers.rs').read_text()
    entry=(src/'entry_file.rs').read_text()
    fragments=[h[h.index('pub(super) fn '+name):h.index('\n}',h.index('pub(super) fn '+name))+2]
               for name in ['compiler_call','described']]
    fragments.append(entry[entry.index('fn utf8('):entry.index('#[cfg(')])
    (work/'fragments.rs').write_text('\n'.join(fragments))
    shutil.copyfile(oracle/'walk.rs',work/'walk.rs')
    shutil.copyfile(oracle/'adapter/entry.rs',work/'entry.rs')
    uses=set()
    for module in ['members','library_rules','use']:
        body=(src.parent.parent/'tests/it'/(module+'.rs')).read_text()
        for decl in re.findall(r'use [A-Za-z0-9_, ]+ from \\"[.A-Za-z0-9_/@-]+\\"',body):
            uses.add(decl.replace('\\"','"'))
    assert uses
    (work/'uses.txt').write_text('\n'.join(sorted(uses))+'\n')
    command=(work/'recovery.args').read_text().replace('recovery.rs','walk.rs').replace('\nrecovery\n','\nwalk\n')
    messages=[json.loads(l) for l in (work/'cargo.log').read_text().splitlines() if l.startswith('{')]
    lib=next(f for m in messages if m.get('target',{}).get('name')=='exact_plan'
             for f in m.get('filenames',[]) if f.endswith('.rlib'))
    (work/'walk.args').write_text(command+'--extern\nexact_plan='+lib+'\n')
    run(2,'walk_build',['rustc','@walk.args'])
    raw=run(2,'walk',['./walk'])
    path=oracle/'walk.tsv'
    assert raw==path.read_text()
    out=['pub fn test_cli_import_roster() -> bool:']
    count=0
    for line in raw.splitlines():
        tag,*fields=line.split('\t')
        if tag=='call':
            name,stdlib,expected=fields
            out.append(f'\tif cli_compiler_call(name: {literal(name)},stdlib: {stdlib})!={expected}: return false')
        elif tag=='describe':
            source,words,ends,want=fields
            count+=1
            ends=json.loads(ends)
            out+=['\treturn true',f'pub fn test_cli_import_use_{count}() -> bool:',
                  f'\tvar ends: FixedArray[u32,{len(ends)}]=fixed_new()',
                  f'\tvar dst: FixedArray[u8,{len(want.encode())}]=fixed_new()']
            for i,end in enumerate(ends):out.append(f'\tends[{i}]={end}')
            out.append(f'\tif cli_described(path: {literal(source)},names: {literal(words)},ends: ends.as_slice(),edit dst: dst.as_mut_slice())!=as_i64(dst.len): return false')
            out.append(f'\tif not dst.as_slice().eq_at(0,{literal(want)}): return false')
        else:
            assert tag=='paths' and int(fields[0])>=1000000
            evidence['rungs']['2'][-1].update(paths=int(fields[0]),vectors=len(raw.splitlines())-1)
    source=(work/'imports.lsrk').read_text()
    (work/'walk_test.lsrk').write_text(source+'\n'+'\n'.join(out)+'\n\treturn true\n')
    run(2,'walk_replay',[__import__('os').environ['LASER'],'test','walk_test.lsrk'])

if __name__=='__main__':observe_walk()
