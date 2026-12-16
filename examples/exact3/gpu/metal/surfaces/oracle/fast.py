"""Compile the fixed K tests to wasm for a cheap first refusal, with no Rust build."""
import os,re,shutil,subprocess,sys
from pathlib import Path
from slots import providers

def run(name):
    work=Path(os.environ['TMPDIR'])/('fast-'+name)
    work.mkdir(parents=True,exist_ok=True)
    paths=providers+(['gm_surface_actions.lsrk'] if name=='actions' else [])
    if name=='replay':
        paths=['gm_surfaces.lsrk','../shared.lsrk','../native/native_host.lsrk',
               '../native/native_present.lsrk','../shared/gm_callbacks.lsrk']
    for path in paths:
        shutil.copyfile(path,work/Path(path).name)
    source=Path('oracle/'+name+'.lsrk').read_text()
    if name=='replay':
        vectors=Path('oracle/vectors').read_text().splitlines()
        for i in range(0,len(vectors),10):
            source+='\npub fn test_vector_%d() -> bool:\n\tfacets fuel\n'%i
            for row in vectors[i:i+10]:
                source+=f'\tif not ({row}): return false\n'
            source+='\treturn true\n'
    cases=re.findall(r'^(?:pub )?fn (test_\w+)\(\) -> bool:',source,re.M)
    assert cases
    source+='\n@export_abi\npub fn gm_run_cases() -> u32:\n\tfacets fuel\n'
    for i,case in enumerate(cases,1):
        source+=f'\tif not {case}(): return {i}\n'
    source+='\treturn 0\n'
    (work/'cases.lsrk').write_text(source)
    subprocess.run([os.environ['LASER'],'build','cases.lsrk','--release','--target=wasm32',
                    '-o','cases.wasm'],cwd=work,check=True)
    js="""
    const {instance:{exports:api}}=await WebAssembly.instantiate(
        (await import("node:fs")).readFileSync("cases.wasm"))
    const p=api.__heap_base.value
    api.memory.grow(1)
    const status=api.laser_gm_run_cases(p)
    if(status)throw Error('trap '+status)
    const failure=new DataView(api.memory.buffer).getUint32(p,true)
    if(failure)throw Error(process.argv[failure])
    """
    subprocess.run(['node','--input-type=module','-e',js,*cases],cwd=work,check=True)
    print(name,len(cases),'passed',flush=True)
    return len(cases)

if __name__=='__main__': run(sys.argv[1])
