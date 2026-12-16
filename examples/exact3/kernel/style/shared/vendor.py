"""Write the K-only consumer module for the requested style entry points."""
from pathlib import Path
import os,re,sys,runpy
root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root/'oracle'))
from focus import decl,focus
from groups import declared

def motion_source(source,body,entries):
    # Select full declarations from the same unchanged motion snapshot as wire.
    files=['types','foundation/word','foundation/easing','foundation/math','foundation/velocity','springs/spring','paint/property',
           'transitions/transition','transitions/parse','animation/animation','animation/animation_parse']
    text=source(['vendor/kernel/schema/vocabulary','vendor/kernel/schema/build/rows','vendor/kernel/schema/metrics','vendor/kernel/schema/build/scale']+['vendor/base/snapshot/007/libm/'+p for p in ('single','trig','elementary','binary','fused','roots','logarithm','power')]+['vendor/motion/'+p for p in files])
    marker='\n// Imported motion declarations.\n'
    text=focus(text+marker,marker,entries)
    seen=set(m[1] for m in decl.finditer(body))
    matches=list(decl.finditer(text))
    return ''.join(text[m.start():matches[i+1].start() if i+1<len(matches) else len(text)]
                   for i,m in enumerate(matches) if m[1] not in seen)

def files():
    return sorted((root/'shared/linked').glob('*.lsrk'))

def extend(source,body):
    entries=source(['shared/linked/'+p.stem for p in files()])
    return body+'\n'+motion_source(source,body,entries)+'\n'+entries

def module(body,which):
    if "resolve" in which and "theme" not in which:
        which=[*which,"theme"]
    if "computed" in which and "tree" not in which:
        which=[*which,"tree"]
    selected=[p for p in files() if not which or p.stem in which]
    assert selected and (not which or set(which)=={p.stem for p in selected}),which
    names=[]
    for p in selected:
        names+=re.findall(r'(?m)^pub (?:fn|record) (\w+)',p.read_text())
        exports=p.with_suffix('.exports')
        if exports.exists():
            names+=exports.read_text().split()
    keys={p.stem for p in selected}
    if 'projection' in keys:
        names+=['KsStoredProperty','ks_props_new','ks_props_set','ks_props_remove',
                'ks_props_next','ks_props_clone','ks_props_find','ks_storage_capture',
                'ks_storage_project','ks_storage_inherit','ks_style_props_get']
    if 'paint' in keys:
        names+=['ks_theme_table','ks_theme_put','ks_color_pack']
    assert names
    marker='\n// End of style module.\n'
    text=focus(body+marker,marker,' '.join(names))
    declared(text)
    # This module is called by K. The host ABI belongs to the importing root.
    return text.replace('@export_abi\n','')

def main(output,which):
    import tempfile
    os.chdir(root)
    sys.argv=[sys.argv[0],'build']
    with tempfile.TemporaryDirectory() as scratch:
        os.environ.setdefault('CARGO_TARGET_DIR',scratch)
        import check
        body=check.production(check.prepare(Path(scratch),{},False))
        output.write_text(module(body,which))

if __name__=='__main__':
    if len(sys.argv)<2:
        raise SystemExit('usage: python3 -B shared/vendor.py DEST.lsrk ['+' '.join(p.stem for p in files())+']')
    main(Path(sys.argv[1]).resolve(),sys.argv[2:])
