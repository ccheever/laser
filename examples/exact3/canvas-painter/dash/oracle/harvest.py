import os,shutil
def harvest(run,rust,work,src,target):
    # Compile private modules for observation, retaining the pinned tests.
    # Public results are taken from the separately built stock rlib.
    names=['exact-canvas','exact-canvas-painter','exact-canvas-painter-dash','exact-gpu-painter']
    run(2,'cargo','build','--offline','--locked',*[arg for name in names for arg in ('-p',name)],cwd=rust)
    out=target/'debug'
    args=['-Ldependency='+str(d) for d in sorted({p.parent for p in out.rglob('*.rlib')})]
    for name in names:
        lib=name.replace('-','_')
        args.extend(['--extern',lib+'='+str(out/('lib'+lib+'.rlib'))])
    pin=rust/'canvas-painter/dash'
    root=work/'observer'
    shutil.copytree(pin/'src',root)
    def hook(name,edits,tail):
        p=root/(name+'.rs')
        s=p.read_text()
        for a,b in edits:
            assert s.count(a)==1,a
            s=s.replace(a,b)
        p.write_text(s+'\n'+tail)
    hook('cursor',[('    items: &\'a [T]', '    pub items: &\'a [T]')],'')
    hook('dash',[('struct Dash {','struct Dash {\n    raw: Vec<f64>,'),
                 ('Self { intervals, period }','Self { intervals, period,raw:vec![] }'),
                 ('pub fn new(','pub fn stock_new('),('fn centreline(','fn stock_centreline('),
                 ('fn cuts(','fn stock_cuts('),('self.cuts(','self.stock_cuts('),
                 ('Measured::contours(','Measured::stock_contours('),('walk.segment(', 'walk.stock_segment('),('use crate::measure::{Measured, tidy}', 'use crate::measure::{Measured, stock_tidy as tidy}')],
                 (src/'oracle/dash_observer.rs').read_text())
    hook('measure',[('pub fn segment(', 'pub fn stock_segment('),('fn tidy(', 'fn stock_tidy('), ('pub fn contours(','pub fn stock_contours('),('fn locate(','fn stock_locate('),
                    ('self.locate(start','self.stock_locate(start'),('self.locate(stop','self.stock_locate(stop')],
                    (src/'oracle/measure_observer.rs').read_text())
    hook('lib',[],'mod observe;')
    shutil.copyfile(src/'oracle/observe.rs',root/'observe.rs')
    os.environ['CARGO_MANIFEST_DIR']=str(pin)
    run(2,'rustc','--edition=2024','--test','-O','-Cdebug-assertions=yes','observer/lib.rs',*args,'-o','observe')
    log=run(2,'./observe','--test-threads=1')
    assert '33 passed' in log
    print((work/'vectors.bin').stat().st_size, 'bytes',len((work/'names').read_text().splitlines()),'frames')
