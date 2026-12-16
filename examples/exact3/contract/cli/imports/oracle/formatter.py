"""Run the untouched format-only case with the syntax group's formatter."""
from pathlib import Path
import json,os,re,shutil
from group_runner import run,work,rust,laser,repo,oracle,evidence

def join(vendor):
    files=[repo/'vendor/base'/(name+'.lsrk') for name in ('fields','text','radix','number')]
    files+=[repo/'vendor/contract/syntax/shared.lsrk']
    for root in ('lex','tree','format'):
        files.extend(vendor/root/k for k in (vendor/root/'sources.txt').read_text().split())
    parts=[]
    for f in files:
        text=f.read_text()
        if f==files[0]: text=text.replace('pub record ','record ')
        if f==files[3]:
            line,text=text.split('\n',1)
            assert line=='from "fields.lsrk" import base_Decimal, base_Width'
        parts.append(re.sub('^\t+',lambda m:'  '*len(m[0]),text,flags=re.M).rstrip('\n')+'\n')
    return ''.join(parts)

def check(vendor=None,folder=None):
    folder=folder or work/'formatter'
    vendor=vendor or repo/'vendor/formatter'
    folder.mkdir(exist_ok=True)
    def step(key,args,**kw):
        return run(2,'formatter_'+key,args,cwd=folder,**kw)
    syntax=repo.parent/'../syntax'
    step('join',['python3',syntax/'oracle/join.py','.','lex','tree','format'])
    src=join(vendor)
    assert src==(folder/'joined.lsrk').read_text()
    cst=(vendor/'cst_build.lsrk').read_text()
    assert cst==(syntax/'cursor/cst_build.lsrk').read_text()
    (folder/'joined.lsrk').write_text(src+cst)
    output=run(1,'formatter_build',[laser,'build','joined.lsrk','--release','--lean',
               '--target=native64','--emit-abi','abi','--static-lib','libfmt.a'],cwd=folder)
    m=re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',output)
    if m: evidence['rungs']['1'][-1].update(approved=int(m[1]),residual=int(m[3]))
    target=folder/'work/contract/syntax/src'
    shutil.copytree(rust/'contract/syntax/src',target,dirs_exist_ok=True)
    step('install',['python3',syntax/'format/oracle/adapter/install.py'])
    # Count actual native returns. Either fixture admits an identity
    # formatter, so a second comparison also needs a changed result.
    bindings=(folder/'abi/joined.rs').read_text()
    bindings,n=re.subn(r'let st = unsafe \{ laser_(cs_format|cs_fmt_layout)\(.*?;\n',
                        r'\g<0>    println!("returned \1");\n',bindings)
    assert n==2
    (folder/'instrumented.rs').write_text(bindings)
    step('abi',['rustc','--edition=2024','--crate-name','format_ffi','--crate-type','rlib','-O',
                'instrumented.rs','-L','native=.','-l','static=fmt','-o','libformat_ffi.rlib'])
    files=[Path(f) for l in (work/'cargo.log').read_text().splitlines() if l.startswith('{')
           for f in json.loads(l).get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))]
    def lib(name): return next(f for f in files if f.name.startswith('lib'+name+'-') and f.suffix=='.rlib')
    deps=[arg for directory in sorted({f.parent for f in files}) for arg in ('-L','dependency='+str(directory))]
    (folder/'syntax.args').write_text('\n'.join(['--edition=2021','--crate-name','contract_syntax','--crate-type','rlib',
        '-C','debuginfo=0','work/contract/syntax/src/lib.rs','--extern','format_ffi=libformat_ffi.rlib',
        '--extern','exact_motion='+str(lib('exact_motion')),*deps,'-o','libcontract_syntax.rlib'])+'\n')
    step('syntax',['rustc','@syntax.args'])
    name='a_members_file_formats_as_a_component_does'
    body=(rust/'contract/cli/tests/it/members.rs').read_text()
    case=re.search(r'^#\[test\]\nfn '+name+r'\(\) \{.*?^\}',body,re.M|re.S)[0]
    (folder/'case.rs').write_text(case+'''
#[test]
fn spacing(){
    let src="members App\\n  state picked=0\\n  action pick(x: option<string>)\\n    picked=1\\n";
    let value=contract_syntax::fmt::format(src).unwrap();
    assert_ne!(src,value);
    println!("rendered {:?}",value);
}
''')
    outputs={}
    for arm,path in [('rust',lib('contract_syntax')),('adapter','libcontract_syntax.rlib')]:
        args=['--edition=2021','--test','case.rs','--extern','contract_syntax='+str(path),*deps,
              '-L','dependency=.','-L','native=.','-o','case_'+arm]
        (folder/(arm+'.args')).write_text('\n'.join(args)+'\n')
        step(arm+'_build',['rustc','@'+arm+'.args'])
        for test in (name,'spacing'):
            text=step(arm+'_'+test,['./case_'+arm,'--exact',test,'--nocapture'],FMT_BYPASS='')
            assert '1 passed' in text
            if arm=='adapter':
                counts=[text.count('returned '+k+'\n') for k in ['cs_format','cs_fmt_layout']]
                assert counts==([2,2] if test==name else [1,1]),(text,counts)
                evidence['rungs']['2'][-1].update(case=test,format_returns=counts[0],layout_returns=counts[1])
            if test=='spacing': outputs[arm]=re.search(r'rendered (.*)',text)[1]
    assert outputs['rust']==outputs['adapter']
    for mode in ['format','drive','layout','tokens']:
        text=step('bypass_'+mode,['./case_adapter','--exact','spacing'],exits=(101,),FMT_BYPASS=mode)
        assert '1 failed' in text
    evidence['formatter']={'case':'members::'+name,'stock':outputs['rust'],'adapter':outputs['adapter'],
                           'refused':['format','drive','layout','tokens']}
