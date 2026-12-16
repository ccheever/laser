"""Preserve subprocess and spelling inputs beyond the source stream."""
import hashlib
import json
from pathlib import Path
import re
from vectors import literal

def generate(cli,work):
    src=Path(__file__).parent
    lower=cli/'vendor/contract/lower'
    names=['\n'.join((lower/(part+'.lsrk')).read_text() for part in
           ['foundation/bytes','foundation/style_table','foundation/style_names','tags/tables','tags/lookup']),
           (src/'names.in').read_text()]
    names[0]=names[0].replace('import base_validate','import base_validate, base_scalar').replace('import base_padded','import base_padded, base_nibble')
    names[0]='from "number.lsrk" import base_digits'+'\n'+names[0]
    names[0]+='\n'+'\n'.join((cli/'vendor/contract/syntax'/(part+'.lsrk')).read_text() for part in ['shared','lex/text','lex/lib','lex/grammar_table','tree/state'])
    # Keep the no_alloc certificates visible to Lean on the Wasm join.
    text=(cli/'vendor/base/text.lsrk').read_text()
    names[0]=re.sub('^from "text.lsrk".*\n','',names[0],flags=re.M)
    names[0]+='\n'+re.sub('^\t+',lambda m:'  '*len(m[0]),text,flags=re.M)
    commands=[(src/'commands.in').read_text()]
    def add(dest,what,expr):
        dest.append(f'pub fn test_cli_{what}_{len(dest)}() -> bool:\n  return {expr}\n')
    def stable(data):
        # Keep the quoted Unicode suffix in all path arguments and messages.
        for base in [work,work.resolve()]:
            data=re.sub(re.escape(str(base).encode())+rb'/exact-json-([\w-]+?)-\d+-',rb'$TMP/\1-PID-',data)
        return data
    size=0
    renamed=0
    frames=[]
    for group,case,i,_,_ in json.loads((work/'observed.json').read_text()):
        for line in (work/group/f'{i}.log').read_text().splitlines():
            key,*args=line.split('\t')
            if key=='cli':
                argv,status,out,err=args
                words=[stable(bytes.fromhex(b)) for b in argv.split(',')]
                data=b''.join(b+b'\0' for b in words[1:])
                out,err=map(lambda x:stable(bytes.fromhex(x)),[out,err])
                add(commands,'process',f'cli_process(cmd: {literal(words[0])},args: {literal(data)},status: {status},stdout: {literal(out)},stderr: {literal(err)})')
            elif key=='name':
                n,origin=[literal(bytes.fromhex(b)) for b in args]
                add(names,key,f'cli_kind(name: {n},origin: {origin})')
            elif key=='motion':
                add(names,key,f'cl_style_names_lookup(name: {literal(bytes.fromhex(args[0]))})!=CL_NONE')
            elif key=='rename':
                old,new=[literal(bytes.fromhex(b)) for b in args]
                add(names,key,f'cli_hint(index: {renamed},old: {old},fresh: {new})')
                renamed+=1
            elif key=='size':
                size=int(args[0])
                error=(cli/'shared.lsrk').read_text().split('pub record CliCompileError:\n')[1].split('\n\n')[0]
                fields=error.splitlines()
                assert all(': u32' in field for field in fields)
                add(commands,key,f'{size}<128 and 4*{len(fields)}<128')
            else: continue
            expr=(commands if key in ['size','cli'] else names)[-1]
            frames.append('\t'.join([group,case,key,hashlib.sha256(expr.encode()).hexdigest()]))
    # Values passed directly to other crates still cross the K spelling gate.
    import os
    spelling=(Path(os.environ['RUST_TREE'])/'contract/cli/tests/it/spelling.rs').read_text()
    examples=re.findall(r'(CornerShape::check|role|Transitions::parse|Keyframes::parse|Property::from_author_name|renamed_token)\(\s*"([^"]+)"',spelling)
    assert len(examples)==12,examples
    for func,value in examples:
        prop={'CornerShape::check':'corner-shape','role':'color','Transitions::parse':'transition',
              'Keyframes::parse':'animation','renamed_token':'clip-path'}.get(func)
        if prop is None:
            add(names,'author',f'cl_style_names_lookup(name: {literal(value.encode())})==CL_NONE')
            continue
        allowed=value not in ['-apple-continuous','-apple-system-fill','translate spring(300, 30, 1)','tint-color 1s','--exact-tint 1s']
        add(names,'value',f'cli_style_value(property: {literal(prop.encode())},value: {literal(value.encode())},allowed: {str(allowed).lower()})')
    print(len(commands)-1,len(names)-2,'commands and spelling tests')
    assert size and renamed==13
    (work/'commands_test.lsrk').write_text('\n'.join(commands))
    (work/'names_test.lsrk').write_text('\n'.join(names))
    (work/'extra.tsv').write_text('\n'.join(frames)+'\n')
