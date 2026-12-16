"""Join only necessary definitions. Owner builds accept declaration imports."""
import os, json, re, shutil, subprocess, sys
from pathlib import Path
root=Path(__file__).resolve().parent.parent
work=Path(os.environ['TMPDIR'])
laser=os.environ['LASER']
commands=[]

def run(args,negative=False,cwd=work):
    args=list(map(str,args))
    p=subprocess.run(args,cwd=cwd,capture_output=True,text=True)
    cmd=' '.join(args).replace(laser,'$LASER').replace(str(root),'$TEXT').replace(str(work),'$WORK').replace(str(work.parent),'$CARGO_TARGET_DIR').replace(os.environ['RUST_TREE'],'$RUST_TREE')
    commands.append(dict(command=cmd,exit=p.returncode))
    if (p.returncode!=0)!=negative:
        print(p.stderr[-2000:],p.stdout[:1200:],file=sys.stderr)
        raise RuntimeError(cmd)
    return p.stdout

def select(path,names):
    text=path.read_text()
    parts=re.split(r'(?=^(?:pub )?(?:fn|const|record|sum) )',text,flags=re.M)
    picked=[]
    for key in names.split():
        found=[p for p in parts if re.match(r'(?:pub )?(?:fn|const|record|sum) '+key+r'\b',p)]
        assert len(found)==1,key
        picked.append(found[0].replace('@export_abi\n','').removeprefix('pub '))
    return '\n'.join(picked)

def stage():
    base=max((root.parent.parent/'base/snapshot').glob('[0-9][0-9][0-9]'))
    for f in (root/'vendor').rglob('*.lsrk'):
        src=base/f.name if f.parent.name=='base' else root.parent.parent/f.relative_to(root/'vendor')
        assert f.read_bytes()==src.read_bytes(),f
    print('base',base.name,flush=True)
    for f in [root/'records/blocks.lsrk',root.parent/'types.lsrk', root/'vendor/base/fields.lsrk', *list((root.parent/'shared').glob('*.lsrk'))]:
        shutil.copyfile(f,work/f.name)
    return base.name

def providers():
    v=root/'vendor'
    return '\n'.join([
        'from "types.lsrk" import AppleMeasure, AppleSpan, AppleLabel, AppleMetrics, AppleRequest, AppleCompletion',
        'from "fields.lsrk" import base_Width',
        select(v/'base/text.lsrk','base_scalar base_validate'),
        select(v/'base/number.lsrk','base_format_width base_multiply base_scale10 base_shift base_magnitude base_subtract base_digits base_upper base_shortest base_render base_display'),
        select(v/'kernel/schema/common.lsrk','SC_NONE SC_SHORT sc_fits sc_copy sc_byte'),
        select(v/'kernel/schema/fonts.lsrk','sc_font_css'),
        select(work/'labels.lsrk','apple_shared_measure_append apple_shared_label_find apple_shared_label_insert'),
        select(work/'hooks.lsrk','apple_shared_hook_styled_measure apple_shared_hook_begin apple_shared_hook_finish'),
        (root/'measure.lsrk').read_text().replace('@export_abi\n','').replace('pub fn','fn')])

def build(name,owner,code):
    (work/(name+'.lsrk')).write_text(code)
    args=[laser,'build',name+'.lsrk','--owner',owner,'--release','--lean','--emit-abi',name+'abi','--static-lib','lib'+name+'.a','--json']
    result=json.loads(run(args))
    assert result['verification_mode']=='lean4'
    if os.environ.get('APPLE_LIBRARIES'):
        with Path(os.environ['APPLE_LIBRARIES']).open('a') as manifest:
            print(work/('lib'+name+'.a'),file=manifest)
    info=result['lean_ir']
    return dict(approved=info['approved'],residual=info['total']-info['approved'])

def library(name):
    return (root/'lib'/(name+'.lsrk')).read_text()

def extra_source(name):
    if name=='fonts': return 'from "types.lsrk" import AppleFont\n'+library(name)
    return '\n'.join(['from "blocks.lsrk" import AppleTextBlock',
        select(root/'vendor/layout/unit/lib.lsrk','LU_FIT_ALLOWANCE LU_MIN LU_MAX lu_narrow lu_add lu_pixels'),
        select(root/'vendor/scene/bytes.lsrk','scene_put32'),
        select(root/'measure.lsrk','apple_text_visible'),
        select(root/'lib/tier2.lsrk','apple_text_intersects apple_text_place apple_session_stress_reflow'),
        library(name)])

def extra_build(name):
    return build(name,'AppleText'+name.title(),extra_source(name))

def owners():
    return dict(flow=extra_build('flow'),fonts=extra_build('fonts'),tier=tier_build(),bucket=build('bucket','AppleBucket',providers()+library('cache')+library('bucket')),
                styled=build('styled','AppleStyled',providers()+library('styled')+library('callback')))

def tier_source():
    v=root/'vendor'
    return '\n'.join([
        select(v/'base/text.lsrk','base_scalar base_validate'),
        select(v/'layout/unit/lib.lsrk','LU_FIT_ALLOWANCE LU_MIN LU_MAX lu_narrow lu_add lu_pixels'),
        select(v/'scene/reorder_payload.lsrk','scene_utf8'),
        select(v/'scene/bytes.lsrk','scene_put32'),
        select(v/'scene/exgl.lsrk','scene_encode_exgl'),
        library('tier2'),library('corpus')])

def tier_build():
    (work/'tier.lsrk').write_text(tier_source())
    result=json.loads(run([laser,'build','tier.lsrk','--release','--lean','--symbol-prefix','appletexttier_',
                           '--emit-abi','tierabi','--static-lib','libappletexttier.a','--json']))
    assert result['ok'] and result['verification_mode']=='lean4'
    if os.environ.get('APPLE_LIBRARIES'):
        with Path(os.environ['APPLE_LIBRARIES']).open('a') as manifest:
            print(work/'libappletexttier.a',file=manifest)
    return dict(approved=result['lean_approved'],residual=result['lean_total']-result['lean_approved'])

if __name__=='__main__':
    stage()
    print(owners())
