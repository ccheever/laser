from pathlib import Path

def between(t,a,b):
    start=t.index(a)
    return t[start:t.index(b,start)]

def phases(src):
    a=(src/'authored.rs').read_text()
    g=(src/'source_geometry.rs').read_text()
    spans=dict(mass=between((src/'assembly.rs').read_text(),'    let area = solids.iter()', '\n}'),
               scale=between(a,'    let k = if reach','    let solids:').replace('reach.log2()', 'libm::log2f(reach)'),
               auto=between(a,'    if solids.is_empty()', '\n}'),
               distinct=between(g,'p.n != next.n',' {').replace('p.n','n').replace('next.n','next'),
               extremes=between(g, '        let t = tangent_2d(p.n);','\n    }\n}'))
    code=Path('oracle/phases.rs').read_text()
    for name,value in spans.items():
        code=code.replace('%'+name+'%',value)
    return code

def search(src):
    t=(src/'ccd/search.rs').read_text()
    advance=between(t,'        let floor = prescribed_roots','\n    }\n    unreachable!()')
    for time in ['time','(time + dt).min(remain)']:
        advance=advance.replace(f'return Ok(Some(({time}, Event::Clamp(p.n), advances)));',f'return (true,{time},tiny);')
    return (Path('oracle/ccd.rs').read_text()
            .replace('%loop%',between(t,'    if clear(left)?','\n}'))
            .replace('%gap%',between(t,'a >= 0. && b >= 0.', ' {'))
            .replace('%clear%',between(t,'        if (beta <= 0.', '        if let Some((vn, (contact, raw)))').replace('return Ok(None);','return true;'))
            .replace('%advance%',advance))

def admission(src):
    body=(src/'body.rs').read_text()
    excerpt=between(body,'        let pose = planar(pose.0)?;', '\n    }')
    excerpt=excerpt.replace('w.parent(e).is_none()', '!parented').replace('let target = read::<KinematicTarget>(w, e);','')
    fixture=(src/'../../core/tests/shared/earlier_rows.rs').read_text()
    loops=between(fixture,'    for r0 in [','            out.push((')
    return Path('oracle/read.rs').read_text().replace('%read%',excerpt).replace('%reserved%',loops)
