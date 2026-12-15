from pathlib import Path

def source_tests(work,literal,values):
    _,one,many,*_=values.splitlines()
    tests=f'\nconst FX_ONE: u64=0x{one}\nconst FX_MANY: u64=0x{many}\n'
    for k,path in [('MIX','vendor/math/mix.def'),('SAMPLING','vendor/core/sampling.def'),
                   ('DEF','shaders/definition.def'),('TEXT',work/'definition.rust'),
                   ('WGSL',work/'full.rust'),('LOCAL',work/'local.rust')]:
        tests+=f'const FX_{k}: Slice[u8]='+literal(Path(path).read_bytes())+'\n'
    return tests+Path('oracle/source.lsrk').read_text()
