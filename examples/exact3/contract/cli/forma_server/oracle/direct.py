"""Replay the unchanged direct tests with the existing K Forma grammar."""
import hashlib,os,re,shutil,subprocess
from pathlib import Path
vendor=Path('vendor/forma')

def grammar():
    return ('from "number.lsrk" import base_digits\nfrom "types.lsrk" import FormaScan\nfrom "text.lsrk" import base_validate, base_scalar, base_whitespace\n'+
            '\n'.join(re.sub(r'(?m)^from .*\n','',(vendor/(p+'.lsrk')).read_text()) for p in ['name','lex','conditions','grammar','fmt']))

def build(w,run):
    group=Path('../../../forma')
    for f in vendor.iterdir():
        original=group/('oracle/adapter' if f.suffix=='.rs' else '.' if f.name=='types.lsrk' else 'core')/f.name
        assert f.read_bytes()==original.read_bytes(),f
    shutil.copy(vendor/'types.lsrk',w)
    (w/'design.lsrk').write_text(grammar())
    run(1,os.environ['LASER'],'build','design.lsrk','--release','--lean','--emit-abi','design_abi','--static-lib','libdesign.a')

def library(w,package):
    [lib]=[f for line in (w/'link.rsp').read_text().splitlines() if line.startswith('-Ldependency=') and '/'+package+'/' in line
           for f in Path(line.split('=',1)[1]).glob('lib'+package.replace('-','_')+'-*.rlib')]
    return str(lib)

def base_cases(rust):
    src=(rust/'tests/it/forma_serve_base.rs').read_text()
    base=src[src.index('#[test]\nfn a_lengths_when_under_scheme_dark_is_refused'):]
    cmd=(rust/'tests/it/forma_cli.rs').read_text()
    helper=cmd[cmd.index('fn app('):cmd.index('fn contract(')]
    imports=cmd[cmd.index('#[test]\nfn a_shadcn_import'):cmd.index('/// An icon naming another')]
    return base+'\n'+helper+imports

def replay(w,rust,run,report,count):
    syntax=(vendor/'syntax.rs').read_text()
    # Only the wire reader and parse function. DialKind already belongs
    # to the linked crate. Grow the last output loan to the ABI ceiling.
    original=syntax[syntax.index('struct Row'):].replace('output.len().checked_mul(2).unwrap()',
        '{assert!(output.len()<u32::MAX as usize); output.len().saturating_mul(2).min(u32::MAX as usize)}')
    lex=(rust/'../../forma/src/lex.rs').read_text()
    lib=(rust/'../../forma/src/lib.rs').read_text()
    reference=lib[lib.index('#[derive(Debug, Clone, PartialEq, Eq)]\npub struct Diagnostic'):lib.index('\n}',lib.index('impl Diagnostic {'))+2]
    reference+='\n'+lib[lib.index('const MAX_WORDS:'):lib.index('impl std::fmt::Display for Diagnostic')]
    reference+='\nmod lex{\n'+lex[lex.index('use crate::Diagnostic;'):lex.index('#[cfg(test)]')]+'\n}\n'
    (w/'lex_reference.rs').write_text(reference)
    original=original.replace('0=>return Ok(design(bytes)),','0=>{#[cfg(test)] println!("parsed with K");return Ok(design(bytes))},')
    fmt=(vendor/'fmt.rs').read_text()
    fmt=fmt[fmt.index('pub fn format('):fmt.index('fn replace(')]
    fmt=fmt.replace('crate::syntax::diagnostics','diagnostics')
    fmt=fmt.replace('width=width.checked_mul(2).unwrap();nlines=nlines.checked_mul(2).unwrap();',
                    'let cap=u32::MAX as usize; assert!(width<cap-1 || nlines<cap); width=(width*2).min(cap-1);nlines=(nlines*2).min(cap);')
    original+='\n'+fmt
    (w/'convert.rs').write_text(original)
    callers=hashlib.sha256((original+Path('oracle/design.rs').read_text()).encode()).hexdigest()
    assert callers==Path('oracle/design.sha256').read_text().strip()
    shutil.copy('oracle/design.rs',w)
    (w/'direct.rs').write_text(base_cases(rust))
    cfg=['rustc','--edition=2021','-O','@link.rsp','--extern','stock='+library(w,'exact-forma'),
         '--extern','contract_lower='+library(w,'contract-lower'),'design.rs','-L','.','-lstatic=design']
    run(2,*cfg,'-o','compare_design')
    result=run(2,'./compare_design',str(count))
    parsed={t.split()[0]:int(t.split()[1]) for t in result.splitlines()}
    assert len(parsed)==3 and all(n==count for n in parsed.values())
    report['generated'].update(parsed)
    previous=os.environ.get('CARGO_MANIFEST_DIR')
    os.environ['CARGO_MANIFEST_DIR']=str(rust)
    try:
        run(2,*cfg,'--test','-o','direct')
    finally:
        if previous is None: os.environ.pop('CARGO_MANIFEST_DIR')
        else: os.environ['CARGO_MANIFEST_DIR']=previous
    result=run(2,'./direct','--test-threads=1','--show-output')
    print(result)
    passed=re.findall(r'^test (\w+) \.\.\. ok',result,re.M)
    parsed_designs=result.count('parsed with K')
    assert set(passed)=={'a_lengths_when_under_scheme_dark_is_refused',
                         'a_shadcn_import_with_every_offer_accepted_compiles',
                         'a_design_role_a_shadcn_import_makes_vary_is_named_and_refused',
                         'an_astryx_import_with_every_offer_accepted_compiles'} and parsed_designs==15,result
    report['library_replay']=dict(names=passed,operation='K parser to stock checker and importers plus imported design comparison',
                                  designs=parsed_designs,callers=callers)
