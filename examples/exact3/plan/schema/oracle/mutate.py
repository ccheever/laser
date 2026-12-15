"""Join a fresh kmutate copy. Compare K against the archived Rust vectors."""
import gzip
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

def read(path):
    body=re.sub(r'(?m)^from .*\n','',Path(str(path)+'.lsrk').read_text())
    # Snapshot 006 uses two spaces in digest and tabs elsewhere.
    return re.sub(r'(?m)^(?:  )+',lambda m:'\t'*(len(m[0])//2),body)

def join(*paths):
    return '\n'.join(map(read,paths))+'\n'

def output_test():
    expected=json.loads(Path('oracle/outputs.json').read_text())
    lines=['pub fn test_plan_outputs() -> bool:', 'facets no_gc, fuel',
           'var tape: FixedArray[u32,90000]=fixed_new()',
           'var clean: FixedArray[u8,90000]=fixed_new()',
           'var tmp: FixedArray[u8,90000]=fixed_new()',
           'var dst: FixedArray[u8,160000]=fixed_new()',
           'var hash: FixedArray[u8,32]=fixed_new()',
           'let input=b"'+''.join(f'\\x{x:02x}' for x in gzip.decompress(Path('inputs/format.json.gz').read_bytes()))+'"']
    for i,key in enumerate(['typed.lsrk','compat.rs','constants.lsrk']):
        lines+=[f'let n{i}=plan_schema_generate(input:, mode: {i}, edit ends: tape.as_mut_slice(), edit canonical: clean.as_mut_slice(), edit tmp: tmp.as_mut_slice(), edit dst: dst.as_mut_slice())',
                f'if n{i}<=0: return false',
                f'let size{i}=base_sha256(s: dst.as_slice().take(as_u32(n{i})), edit dst: hash.as_mut_slice())',
                'if base_compare(a: hash.as_slice(), b: b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(expected[key]))+'")!=0: return false']
    return '\n\t'.join(lines+['return true'])+'\n'

def tests(name):
    lead=Path(os.environ.get('PLAN_SHARED','..'))
    digest,rest=gzip.decompress(Path('oracle/vectors.gz').read_bytes()).decode().split('// rows')
    rows,meta=rest.split('// metadata')
    if name in ('rows','wire'):
        gen=Path(os.environ['PLAN_GENERATED'])
        return (join(lead/'types','wire','rows',gen/'constants',gen/'typed','oracle/arena_probe')+
                join('oracle/rows_test').split('pub fn test_plan_schema_reader_boundary')[0]+rows)
    code=join(lead/'types','vendor/base/fields','vendor/base/text','vendor/base/number','vendor/base/radix','vendor/base/pull','vendor/base/ignore','vendor/base/json','vendor/base/digest','cursor','hash','json','digest','value')
    if name in ('hash','digest','value'):
        return code+join('oracle/digest_test')+digest
    code+=join('codec','emit','typed','validate','runtime','descriptors','constants','vocab','rust','generate','oracle/small')
    if name in ('descriptors','codec','json','validate','typed','emit','rust'):
        code+=join('oracle/descriptor_limits')
    if name=='validate':
        from refusals import validation_cases
        code+=validation_cases()
    if name=='json':
        code+=join('oracle/digest_test')+digest
    if name in ('constants','typed','rust','vocab'):
        from capacity import capacity
        code+=capacity(name)
    return code+output_test()

def main():
    name=Path(sys.argv[1]).stem
    code=tests(name)
    names=re.findall(r'^pub fn (test_\w+)\(',code,re.M)
    assert names
    code+='\npub fn main() -> u32:\n\tfacets no_gc, fuel\n'
    for i,fn in enumerate(names):
        code+=f'\tif not {fn}(): return {i+1}\n'
    code+='\treturn 0\n'
    with tempfile.TemporaryDirectory() as work:
        Path(work,'mut.lsrk').write_text(code)
        subprocess.run([os.environ['LASER'],'build','mut.lsrk','--exe','test-mut'],check=True,cwd=work,timeout=45)
        p=subprocess.run(['./test-mut'],cwd=work,capture_output=True,timeout=10)
        if p.returncode or p.stdout.strip()!=b'0':
            print(names,p.returncode,p.stdout[:120],p.stderr[:120])
            sys.exit(1)

if __name__=='__main__':
    main()
