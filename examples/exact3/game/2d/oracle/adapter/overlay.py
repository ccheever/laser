"""Use a disposable copy. Load checked, generated bindings as a distinct crate."""
import hashlib,os,re,shutil
from pathlib import Path
here=Path(__file__).resolve().parent

def patch(src,constants):
    from . import physics
    physics.patch(src)
    from . import sprite_payload
    sprite_payload.patch(src)
    from . import held
    held.patch(src)
    from . import install
    install.patch(src)
    from . import layers
    layers.patch(src)
    from . import kinds
    kinds.patch(src)
    path=src/'refusal.rs'
    from . import refusal
    path.write_text(refusal.patch(path.read_text()))
    bands,rest=constants.split('// quad')
    rest,metrics=rest.split('// metrics')
    (src/'metrics.rs').write_text(metrics)
    shutil.copy(here/'font.rs',src)
    quad,kinds=rest.split('// kinds')
    (src/'bands.rs').write_text(bands)
    (src/'quad.rs').write_text(quad)
    (src/'kinds.rs').write_text(kinds)
    shutil.copy(here/'encode.rs',src)
    shutil.copy(here/'sort.rs',src)
    shutil.copy(here/"shader.rs",src)

    text=src/'text.rs'
    t=text.read_text()
    t=t[:t.index('pub(crate) fn prepare(source:')]+(here/'prepare.rs').read_text()+t[t.index('#[derive(Clone, Copy)]\npub(crate) struct LaidGlyph'):]
    t=t[:t.index('pub(crate) trait GlyphSource')]+(here/'layout.rs').read_text()+t[t.index('pub(crate) trait CustomSets'):]
    t=t[:t.rindex('pub(crate) fn layout_each')]+t[t.index('pub(crate) struct TextState'):]
    text.write_text(t)
    from . import text as text_adapter
    text_adapter.patch(src)
    report=src/'report.rs'
    r=report.read_text()
    report.write_text(r[:r.index('pub fn describe(')]+
        r[r.index('/// Aggregate report'):r.index('/// Decodes the summary')]+
        r[r.index('/// Where the look'):r.index("/// A record's rectangle")]+
        (here/'describe.rs').read_text()+r[r.index('pub(super) fn place<'):])

    r=report.read_text()
    report.write_text(r[:r.index('    let ([x0, y0, x1, y1]',r.index('pub(super) fn place_one'))]+'''
    let (bounds,layer,tint,_)=source.bounds(posed)?;
    project(corners(bounds),|p| view.project(posed.pose.transform(p)),layer,tint)
}
''' +(here/'project.rs').read_text())
    atlas=src/'atlas.rs'
    # The reference oracle checks that default order and blend equal
    # the corresponding two fields from the default sprite constructor.
    a=atlas.read_text().replace('        Order::Key(0)\n','        Sprite::cell(0, Vec2::new(0.,0.)).order\n',1)
    a=a.replace('Debug, Default, PartialEq, Eq)]','Debug, PartialEq, Eq)]',1).replace('    #[default]\n','',1)
    a=a.replace('impl Sprite {','''impl Default for Blend {
    fn default() -> Self { Sprite::cell(0, Vec2::new(0.,0.)).blend }
}

impl Sprite {''',1)
    a=a[:a.index('impl Sprite {')]+(here/'sprite.rs').read_text()+a[a.index('/// A texture a game provides'):]
    # The pinned game workspace turns on overflow checks in release.
    # rustc 1.100.1 does not support cfg(overflow_checks) on stable.
    manifest=(src.parents[1]/'Cargo.toml').read_text()
    release=manifest.split('[profile.release]',1)[1].split('[',1)[0]
    assert re.search(r'^overflow-checks\s*=\s*true\s*$',release,re.M)
    atlas.write_text(a[:a.index('impl Atlas {')].replace('use crate::encode::uv;', '')+'const ATLAS_CHECKED: bool = true;\n'+(here/'atlas.rs').read_text())
    shapes=src/'shapes.rs'
    s=shapes.read_text()
    shapes.write_text(s[:s.index('impl Shape {')]+(here/'shape.rs').read_text()+
        'impl Shape {\n'+s[s.index('    pub fn circle('):s.index('    pub fn outline(')]+'}\n'+
        s[s.index('pub(crate) struct ShapesState'):s.index('pub(super) fn geometry')]+
        (here/'geometry.rs').read_text()+(here/'shape_plan.rs').read_text())

    from . import pictures as picture_adapter
    picture_adapter.patch(src)
    pictures=src/'pictures.rs'
    p=pictures.read_text()
    pictures.write_text(p[:p.index('pub(crate) fn pending_particle')]+(here/'pending.rs').read_text()+p[p.index('#[cfg(all(test, debug_assertions))]'):])
    hud=src/'hud.rs'
    h=hud.read_text().replace('clips: Vec<(ClipKey, ClipId, u32)>,','clips: Vec<ClipId>, clip_words: Vec<u32>,')
    h=h.replace('clips: Vec::new(),','clips: Vec::new(), clip_words: Vec::new(),')
    h=h[:h.index('    fn acquire_clip(')]+(here/'clips.rs').read_text()+h[h.index('    fn upsert_record('):]
    for a,b in [('impl HudAnchor {','/// A solid or translucent'),('    fn sort_key(', '    fn words('),('    fn validate_rect(', '    fn base_part(')]:
        start=h.index(a)
        h=h[:start]+h[h.index(b,start):]
    h=h[:h.index('let unit = size')]+h[h.index('let sort =',h.index('let unit = size')):]
    h=h[:h.index('let mut count = 0u32;')]+'''
        let mut bytes=[0u8;12288];
        let count=crate::g2::g2_hud_layout(text.as_bytes(),position.x.to_bits(),position.y.to_bits(),size.to_bits(),alignment as u32,&mut bytes).unwrap();
        assert!(count as usize<=MAX_HUD_TEXT_GLYPHS);
        for (i,chunk) in bytes.chunks_exact(48).take(count as usize).enumerate(){
            Self::upsert_record(out,owner,base_part+u32::try_from(i).expect("HUD part exceeds u32"),sort,words,chunk.try_into().unwrap(),clip_id);
        }
    '''+h[h.index('if count < old.0',h.index('let mut count = 0u32;')):]
    from . import hold
    h=hold.patch(h)
    hud.write_text(h+(here/'hud.rs').read_text())

def integrate(run,work,target,tree):
    from .trace import bindings,collect
    expected=bindings(work)
    run('rustc','--edition=2021','--cfg','bypass','-O','bypass.rs','-Lnative=.','-lstatic=g2','-o','bypass')
    bypassed=int(run('./bypass'))
    assert bypassed==expected
    digest=hashlib.sha256((work/'libg2.a').read_bytes()).hexdigest()
    native='g2_'+hashlib.sha256(bytes.fromhex(digest)+(work/'observed.rs').read_bytes()).hexdigest()[:16]
    deps=target/'g2-ffi'
    deps.mkdir(exist_ok=True)
    rlib=deps/f'lib{native}.rlib'
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name',native,
        'observed.rs','-Lnative=.','-lstatic=g2','-o',rlib)
    run('rustc','--edition=2021','--extern','k='+str(rlib),here/'constants.rs','-o','constants')
    overlay=work/'overlay'
    overlay.mkdir()
    for filename in ['package.json','rust-toolchain.toml']:
        shutil.copy(tree/filename,overlay)
    for folder in ['game','gpu','apple/world','android/shell']:
        shutil.copytree(tree/folder,overlay/folder,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    src=overlay/'game/2d/src'
    with (src/'lib.rs').open('a') as f:
        f.write(f'\nextern crate {native} as g2;\n')
    patch(src,run('./constants'))
    from .examples import patch as patch_examples
    patch_examples(src.parent/'examples',native)
    from .negative import check as check_sites
    sites=check_sites(run,work,tree,src)
    from .encode_flow import check as check_encoding
    sites.update(check_encoding(run,work,tree/"game/2d/src",src))
    from .shader_flow import check as check_shader
    sites.update(check_shader(run,work,src,rlib))
    # The ordinary tests do not force the forgotten-view path. Call its
    # real helper from the extra driver with every slot in the Rust oracle.
    with (src/'hud.rs').open('a') as f:
        f.write('\npub fn probe_base_part(slot:u8)->u32 {ScreenHud::base_part(slot)}\n')
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[doc(hidden)] pub use hud::probe_base_part;\n')
    for crate in ['2d','tiles']:
        for path in (tree/'game'/crate/'tests').rglob('*'):
            if path.is_file(): assert path.read_bytes()==(overlay/path.relative_to(tree)).read_bytes()
    for flag in ('RUSTFLAGS','RUSTDOCFLAGS'):
        key='CARGO_ENCODED_'+flag
        flags=os.environ[key].split('\x1f') if os.environ.get(key) else os.environ.get(flag,'').split()
        os.environ[key]='\x1f'.join(flags+['-L'+str(deps)])
    from .flow import check as result_flow
    flow=result_flow(run,overlay/"game",work)
    from .host import capabilities,arguments,registration
    host=capabilities(run,overlay/'game',tree,work)
    skip=arguments(host)
    print("Running 2d and tiles in",overlay,flush=True)
    (work/'sites').mkdir()
    os.environ['G2_SITES']=str(work/'sites')
    log=run('cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-2d','-p','exact-game-tiles',
            '--','--test-threads=2',*skip,cwd=overlay/'game')
    counts={p:dict(passed=0,ignored=0) for p in ('exact_game_2d','exact_game_tiles')}
    for line in log.splitlines():
        if 'Running unittests' in line or 'Doc-tests ' in line:
            package=next(p for p in counts if p in line)
        match=re.match(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',line)
        if match:
            counts[package]['passed']+=int(match[1])
            counts[package]['ignored']+=int(match[2])
    assert all(c['passed'] for c in counts.values())
    print(counts)
    timing=run('cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-2d',
               '--test','lantern_sparks','--test','particle_timing','--','--ignored','--test-threads=1',*skip,cwd=overlay/'game')
    if not host['bun']:
        registration(run,overlay/'game',log,work)
        host['registration']='Node with Cargo metadata'
    expected=sum(c['ignored'] for c in counts.values())
    measured=sum(int(n) for n in re.findall(r'test result: ok. (\d+) passed; 0 failed',timing))
    assert measured==expected>0,(measured,expected)
    del os.environ['G2_SITES']
    from .arrival import arrival
    visits=collect(work,log,timing)
    observed,probes,stdout=arrival(run,work,overlay,native)
    return dict(console=stdout,result_flow=flow,adapter_probes=sites,bypass_entries=bypassed,packages=counts,host=host,timing_passed=measured,
                archive_sha256=digest,visits=visits,arrival=observed,probes=probes)
