"""Test-only Wasm. Substitute individual unmodified Rust answers at the ABI."""
from pathlib import Path
import re,json,os

def check(run,d):
    src=Path('oracle/adapter/reader.c').read_text()
    exports=re.findall(r'export_name\("(\w+)"\)',src)
    assert set(exports)=={'prepare','parse','size'}
    src+='''
__attribute__((export_name("trace")))
uint32_t trace(void) {return observed;}
__attribute__((export_name("inject")))
uint32_t inject(uint32_t entry, uint32_t len) {
    observed=0; substitute=entry; rust_size=len;
    return (uint32_t)output_bytes;
}
'''
    src='static uint32_t substitute, observed, rust_size;\n'+src
    for i,name in enumerate(exports):
        # The probe input is a valid, non-empty text. The oracle supplies
        # the length and output bytes. Each module owns its own pointers.
        bit=1<<i
        answer={'prepare':'input_len=n; return (uint32_t)input_bytes;',
                'parse':'parsed=rust_size; return (uint32_t)output_bytes;',
                'size':'return rust_size;'}[name]
        start=src.index('{',src.index('uint32_t reader_'+name+'('))+1
        src=src[:start]+f'\n    if (substitute=={bit}) {{ {answer} }}\n'+src[start:]
        call='laser_web_active_reader_'+name+'('
        assert src.count(call)==1
        src=src.replace(call,f'(observed|={bit}, {call}')
        p=src.index(call)
        end=src.index(')',src.index('&'+{'prepare':'result','parse':'parsed','size':'n'}[name],p))
        src=src[:end]+')'+src[end:]
    (d/'trace.c').write_text(src)
    run(os.environ['LASER'],'build',d/'webactive.lsrk','--release','--lean','--target=wasm32',
        '--wasm-shim',d/'trace.c','--wasm-opt-size','-o',d/'trace.wasm')
    return json.loads(run('node','oracle/reader_guard.mjs',d/'reference_out/reader.wasm',d/'trace.wasm',*exports))
