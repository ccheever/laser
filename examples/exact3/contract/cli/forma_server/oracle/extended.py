from pathlib import Path
import json, os, shutil, subprocess

def tools(rust,work,report):
    os.environ["EXACT_ROOT"]=str(rust.parent.parent)
    cmd=['cargo','build','--offline','--locked','-p','contract','--bin','contract','--message-format=json']
    lines=subprocess.check_output(cmd,cwd=rust,text=True)
    paths=set()
    libraries={}
    for entry in map(json.loads,lines.splitlines()):
        if entry['reason']!='compiler-artifact': continue
        for file in entry['filenames']:
            paths.add(Path(file).parent)
            if file.endswith('.rlib'): libraries[entry['target']['name']]=file
        if entry['target']['name']=='contract' and entry['executable']:
            os.environ['CONTRACT']=entry['executable']
    args=[f'-Ldependency={path}' for path in sorted(paths)]
    for name in ['contract','sha2','serde_json']:
        args.extend(['--extern',name+'='+libraries[name]])
    report['rungs']['2'].append(dict(command=' '.join(cmd),exit=0,linked=['contract','sha2','serde_json']))
    (work/'link.rsp').write_text('\n'.join(args)+'\n')
    src=(rust/'src/forma_serve.rs').read_text()
    importer=(rust/'src/forma_import.rs').read_text()
    design=(rust/'tests/it/forma_cli.rs').read_text()
    def item(s,prefix):
        a=s.index(prefix)
        return s[a:s.index('\n}',a)+2]+'\n'
    original=item(src,'pub fn digest(')+item(importer,'pub(crate) fn marks_only(')
    original+=design[design.index('const DESIGN:'):].split('";',1)[0]+'";\n'
    (work/'original.rs').write_text(original)
    shutil.copy('oracle/adapter/packet.rs',work)
    shutil.copy('oracle/extended.rs',work)

def replay(i,row,lit):
    kind,x,tag,*ids=row.split(' ')
    data=lit(bytes.fromhex(x))
    v=[f'pub fn test_cli_fs_{kind}_{i}() -> bool:', 'facets fuel']
    if kind=='digest':
        v+=['var dst: FixedArray[u8,64]=fixed_new()',
            f'if cli_digest(s: {data}, edit dst: dst.as_mut_slice())!=64: return false',
            f'return dst.as_slice().eq_at(0,b"{tag}")']
    if kind=='route': v+=[f'return cli_fs_route({data})=={tag}']
    if kind=='argv':
        v+=['var ids: FixedArray[u32,2]=fixed_new()',
            f'if cli_forma_run(s: {data}, edit ids: ids.as_mut_slice())!={tag}: return false',
            f'return ids[0]=={ids[0]} and ids[1]=={ids[1]}']
    return '\n\t'.join(v)
