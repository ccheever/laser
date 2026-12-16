import json, subprocess, shutil
from stage import root, work

def run():
    src=(root/'oracle/vectors.rs').read_text()
    (work/'position_inputs.rs').write_text(src[:src.index('fn hex(')])
    src=(root/'oracle/adapter/bridge.rs').read_text()
    start=src.index('fn with_dial_range(')
    (work/'position_adapter.rs').write_text('pub '+src[start:src.index('#[derive(',start)])
    shutil.copyfile(root/'oracle/positions.rs',work/'positions.rs')
    shutil.copyfile(root/'oracle/adapter/errors.rs',work/'errors.rs')
    results={}
    for checked in ('no','yes'):
        for debug in ('no','yes'):
            options=['-C','overflow-checks='+checked,'-C','debug-assertions='+debug]
            subprocess.run(['rustc','--edition=2021','-O',*options,'--extern','design=libdesign.rlib',
                            'positions.rs','-o','positions'],cwd=work,check=True)
            answers,errors,panics=json.loads(subprocess.check_output(['./positions'],cwd=work))
            assert answers and errors and answers+errors+panics>=1_000_000
            assert bool(panics)==(checked=='yes')
            results[' '.join(options)]=dict(answers=answers,refusals=errors,panics=panics)
            print(options,answers,errors,panics,flush=True)
    return results

if __name__=='__main__': run()
