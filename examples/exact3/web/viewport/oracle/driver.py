"""Run the committed independent byte oracle through the generated Rust ABI."""
import os
from pathlib import Path
def native(work,run,rows):
    data=work/'adopt.txt'
    answer=next(r[-1]['Ok'] for r in rows if r[:3]==[0,0,0])
    data.write_text(answer)
    # The generated ABI is sealed in an rlib, separate from forbid(unsafe_code).
    # A second build bypasses the generated function before the actual call.
    path=work/'viewport.rs'
    env=dict(os.environ,ABI=str(path),ADOPTION=str(data))
    src=Path('oracle/adapter/bypass.rs').read_text()
    for bypass in [False,True]:
        current=work/'bypass.rs'
        code=src
        if bypass:
            start=src.index('    let size=')
            code=src[:start]+'    status[0]=0; let size=0;\n'+src[src.index('    assert_eq!'):]
        current.write_text(code)
        run('rustc','--edition=2021',current,'-L',work,'-lstatic=viewport','-o',work/'bypass',env=env)
        run(work/'bypass',reject=bypass)
    return 'adopt_rows early success refused'
