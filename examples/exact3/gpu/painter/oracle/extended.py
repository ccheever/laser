"""Audit controls and generated differentials, always part of the full check."""
from pathlib import Path
import artifacts, boundaries, re, shutil

def check(s,r,target,run,test,e,laser,math_deps):
    totals={}
    for path in sorted(Path('oracle/boundaries').glob('*.lsrk')):
        name=path.stem
        body,_=boundaries.cases(name)
        test(body,'boundary_'+name)
        totals[name]=e['runs'][-1]['passed']
    e['boundaries']=totals
    portable={}
    for name in ('color','inbox','cache','journal','raster'):
        unit='boundary_'+name
        run(laser,'build',s/(unit+'.lsrk'),'--release','--lean','--target=wasm32','-o',s/(unit+'.wasm'))
        run('node','oracle/engine_wasm.js',totals[name],unit)
        portable[name]=totals[name]
    e['boundary_wasm']=portable
    for index,(name,before,after) in enumerate([
                              ('refusal','4096 copies','4095 copies'),
                              ('refusal','prefix: b"Multiply"','prefix: b"Overlay"'),
                              ('color','alpha|0x00400000','0x7fc00000'),
                              ('journal','i+=t.assemble','i+=0'),
                              ('journal','slab[at+6]=c.dy','slab[at+6]=c.dx'),
                              ('journal','dst[base+2]=src[at+12]','dst[base+2]=src[at+1]'),
                              ('journal','alpha: src[at+11]','alpha: src[at+10]'),
                              ('cache','if resident: return 0','if false: return 0'),
                              ('cache','let charge=gp_staging(w: g.w,h: g.h','let charge=gp_staging(w: g.w,h: g.w'),
                              ('inbox','q.count=index+1','q.count=index'),
                              ('inbox','row=next','row=rows[0]'),
                              ('driver','used=used+data.len','used=data.len'),
                              ('driver','phase=action+1','phase=action'),
                              ('driver','slot*dim*dim/2','slot*dim*dim/4'),
                              ('path','item.depth<16','item.depth<15'),
                              ('blur','left>=4294967295-right','left>4294967295-right'),
                              ('blur','if not gp_image_fits(width:,height:):','if false:'),
                              ('blur','gp_max(a: w, b: h)>4294967295-2*r','false'),
                              ('path','item.depth>=18','item.depth>=17'),
                              ('resources','offset>4294967295-base','false and offset>4294967295-base'),
                              ('raster','if a==b: return f32_to_bits(a)>f32_to_bits(b)','if a==b: return false'),
                              ('raster','checked and width>4294967295-sx','checked and width>=4294967295-sx'),
                              ('raster','let end=sx+%width','let end=sx+width'),
                              ('raster','let size=n-half','let size=half'),
                              ('raster','sy==y and end<=x','sy==y and end<x'),
                              ('cache','by: as_u32((bearing>>16)&65535)','by: as_u32(bearing&65535)'),
                              ('inbox','rows[index]=row','rows[0]=row'),
                              ('journal','tiles[count]=row','tiles[count]=input')]):
        body,_=boundaries.cases(name)
        assert before in body
        test(body.replace(before,after,1),f'audit_seed_{name}_{index}',True)
    run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name=gp_k",s/"abi/painter.rs",
        "-L",s,"-lstatic=gp","-o",s/"libgp_k.rlib")
    run('rustc','--edition=2024','-O','oracle/generated.rs',*math_deps,
        '-L',s,'-L','dependency='+str(artifacts.device().parent),
        '--extern','exact_gpu_painter='+str(target/'release/libexact_gpu_painter.rlib'),
        '--extern','gp_k='+str(s/'libgp_k.rlib'),'--extern','gp_exgl='+str(s/'libgp_exgl.rlib'),
        '-o',s/'generated')
    e['math']={}
    e['growth']=[]
    for row in run(s/'generated').splitlines():
        print(row)
        tag,*values=row.split()
        if tag in ('gaussian','zero_bounds'):
            e[tag]=int(values[0])
        elif tag=='math':
            name,n,diff,ulp=values
            e['math'][name]=dict(libm='0.2.16',matched=int(n),platform_differences=int(diff),max_ulp=int(ulp))
        elif tag=='growth':
            assert len(values)==4
            e['growth'].append(dict(zip(['edges','rust_us','k_us','words'],map(int,values))))
        elif tag=='exgl':
            enc,valid,bad,*versions=map(int,values)
            assert min(enc,valid+bad)>=1_000_000 and valid==sum(versions)
            e['grammar']=dict(seed=0x9ca8ba13,encoded=enc,decoded=valid,refused=bad,accepted_by_version=versions)
    assert e['zero_bounds']==8 and e['gaussian']>=200000
    assert 'grammar' in e and e['growth'] and set(e['math'])=={'sin','cos','exp','hypot'}

def verify_adapter(s,r,target,run,e):
    import bypass
    bypass.verify(s,r,run,e)
