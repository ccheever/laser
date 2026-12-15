import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
rust = Path(os.environ['RUST_TREE']).resolve()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve().parent / 'emit'
work.mkdir(exist_ok=True)
laser = os.environ['LASER']
report = dict(host=platform.platform(), compiler_pin=os.environ['K_PIN'],
              exact3_pin=(Path(os.environ['KPORT'])/'exact3-pin').read_text().strip(),
              rustc_version=subprocess.check_output(['rustc','--version'],text=True).strip(),
              rungs={'1':[], '2':[], '3':[]})

def run(rung, args, cwd=work):
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,text=True)
    s=p.stdout
    line=' '.join(map(str,args)).replace(laser,'$LASER').replace(str(work),'$WORK')
    entry=dict(command=line,exit=p.returncode)
    report['rungs'][str(rung)].append(entry)
    print(line,s[-550:])
    if p.returncode:
        entry['failure']=s[-1800:]
        raise RuntimeError(line)
    return s

def build():
    for f in Path('vendor/base').glob('*.lsrk'):
        shutil.copyfile(f,work/f.name)
    code='from "text.lsrk" import base_validate\n'
    code+='\n'.join(Path(n).read_text() for n in Path('order').read_text().split())
    (work/'emit.lsrk').write_text(code)
    s=run(1,[laser,'build','emit.lsrk','--lean','--release','--emit-abi','abi','--static-lib','libemit.a'])
    a,b=map(int,re.search(r'LEAN (\d+)/(\d+)',s).groups())
    report.update(approved=a,residual=b-a)
    return code

def replay(code,fields):
    for i,row in enumerate(fields.splitlines()):
        s,want=row.split('\t')
        code+=f'''
pub fn test_cli_emit_field_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8,64]=fixed_new()
	if cli_emit_name(s: b"{s}", field: true, edit dst: dst.as_mut_slice())!={len(want)}: return false
	return dst.as_slice().eq_at(0,b"{want}")
'''
    (work/'replay.lsrk').write_text(code)
    output=run(2,[laser,'test','replay.lsrk','--json'])
    report['vectors']=len(fields.splitlines())
    assert report['vectors']>0

def rustc(source,binary,extra=()):
    command=['cargo','build','--offline','--locked','--release','-p','contract','--lib','--message-format=json']
    with (work/'cargo.log').open('w') as log:
        subprocess.run(command,cwd=rust,stdout=log,check=True)
    report['rungs']['2'].append(dict(command=' '.join(command),exit=0))
    files=[Path(f) for line in (work/'cargo.log').read_text().splitlines()
           for f in json.loads(line).get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))]
    args=['rustc','--edition=2024','-O','-C','panic=abort','-C','lto=thin','-C','codegen-units=2',source,'-o',work/binary]
    for name in ['contract','exact_plan']:
        lib=next(x for x in files if x.name=='lib'+name+'.rlib' or x.name.startswith('lib'+name+'-'))
        args.extend(['--extern',name+'='+str(lib)])
    for folder in sorted({x.parent for x in files}):
        args.extend(['-L','dependency='+str(folder)])
    args.extend(extra)
    (work/'compile.args').write_text('\n'.join(map(str,args[1:]))+'\n')
    run(2,['rustc','@compile.args'])

def main():
    code=build()
    rustc(root/'oracle/fields.rs','fields')
    fields=run(2,['./fields'])
    assert fields==Path('oracle/fields.tsv').read_text()
    replay(code,fields)

if __name__=='__main__':
    try:
        main()
    finally:
        Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
