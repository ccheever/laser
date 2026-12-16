"""Replay boundary cases with the same three arms as the Rust vectors."""
from pathlib import Path
import mutations as m
import sys, subprocess, tempfile, os

def extra(name):
    file=Path('oracle/boundaries')/(name+'.lsrk')
    if not file.exists():
        return ''
    tests=file.read_text()
    # Limit a local arena in an otherwise identical clone to force failures
    # without changing production budgets or requesting a machine-sized job.
    if name in ('stroke','raster'):
        src=m.read(name)
        if name=='stroke':
            body=src[src.index('fn gp_expand('):src.index('@export_abi')]
            for arena,limit in [('dirs',1),('ps',8)]:
                tests+='\n'+body.replace('gp_expand','gp_fail_'+arena).replace(
                    f'var {arena}: Arena[gp_P]=arena_new(0)',f'var {arena}: Arena[gp_P]=arena_new({limit})')
        else:
            row=src[src.index('fn gp_row('):src.index('fn gp_rasterize(')]
            tests+='\n'+row.replace('gp_row','gp_short_row').replace(
                'var cuts: Arena[f32]=arena_new(0)','var cuts: Arena[f32]=arena_new(12)')
            sort=src[src.index('fn gp_sort_events('):src.index('fn gp_quant(')]
            tests+='\n'+sort.replace('gp_sort_events','gp_short_sort').replace(
                'var buf: Arena[gp_Event]=arena_new(0)','var buf: Arena[gp_Event]=arena_new(1)')
            body=src[src.index('fn gp_rasterize('):src.index('fn gp_mask(')]
            tests+='\n'+body.replace('gp_rasterize','gp_fail_strip').replace(
                'var strip: Arena[gp_Edge]=arena_new(0)','var strip: Arena[gp_Edge]=arena_new(1)')
            tests+='\n'+body.replace('gp_rasterize','gp_two_edges').replace(
                'var strip: Arena[gp_Edge]=arena_new(0)','var strip: Arena[gp_Edge]=arena_new(40)')
    if name=='blur':
        # Observe admission at n+right == u32::MAX without running the
        # four billion iterations that follow it. Keep every guard intact.
        src=m.read(name)
        start=src.index('pub fn gp_box_pass(')
        prefix=src[start:src.index('\tfor i in 0..<n:',start)]
        tests+='\n'+prefix.replace('gp_box_pass','gp_line_admitted')+'\treturn true\n'
    if name=='path':
        src=m.read(name)
        body=src[src.index('fn gp_subdivide('):src.index('fn gp_arc(')]
        tests+='\n'+body.replace('gp_subdivide','gp_one_curve').replace(
            'var pending: Arena[gp_Curve]=arena_new(0)','var pending: Arena[gp_Curve]=arena_new(36)')
    return '\n'+tests

def library(name):
    if name=="audit" or name in m.FAMILIES: return m.read(*m.GEOM)
    if name in m.ENGINE: return m.engine.source()
    if name in ('copies','refusal'): return m.copies.source()
    if name=='glyph': return m.read('vendor/base/007/text','glyph')
    return m.driver.source()+m.read('list')

def cases(name):
    return m.focus(library(name)+extra(name))

def check(names):
    for name in names:
        body,tests=cases(name)
        with tempfile.TemporaryDirectory() as work:
            path=Path(work)/(name+'.lsrk')
            path.write_text(body)
            p=subprocess.run([os.environ['LASER'],'test',path],text=True,capture_output=True)
            print(name,p.returncode,(p.stdout+p.stderr)[-700:],flush=True)
            if p.returncode: raise SystemExit(1)
if __name__=='__main__':
    check(sys.argv[1:] or sorted(p.stem for p in Path('oracle/boundaries').glob('*.lsrk')))
