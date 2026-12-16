from pathlib import Path as P
import os, shutil

def harvest(run,work,rust,record):
    scratch=work
    tree=scratch/'reference'
    work=tree/'web/examples/output_harvest'
    work.mkdir(parents=True,exist_ok=True)
    ref=(rust/'delivery.rs').read_text()
    start=ref.index('fn relative_prefix')
    (work/'attach.rs').write_text(next(l for l in ref.splitlines() if l.startswith('const DELIVERY_JS'))+'\n'+ref[start:])
    for name in ['local_delivery.rs','mutation.js','delivery.js']: shutil.copy(rust/name,work)
    for name in ['harvest.rs','local.rs','unicode.rs','page.rs','config_cases.rs']: shutil.copy('oracle/'+name,work)
    attach=(rust/'output.rs').read_text()
    def part(text,first,last):
        i=text.index(first)
        return text[i:text.index(last,i)]
    (work/'document.rs').write_text(''.join([
        part(attach,'pub(crate) const COVERING','pub(crate) fn plan_has'),
        part(attach,'pub(crate) fn covering_css','#[cfg(test)]'),
        part(attach,'pub(crate) fn folded','fn overlap('),
        part((rust/'projection.rs').read_text(),'pub(crate) fn escape(text:', '#[derive(Default)]')]))
    (work/'attribute.rs').write_text(part((rust/'window_mode.rs').read_text(),'pub(crate) fn attribute(words:', '// A pin'))
    for f in ['attach.rs','local.rs','local_delivery.rs','mutation.js','delivery.js']:
        shutil.copy(work/f,scratch)
    shutil.copy(work/'harvest.rs',work/'main.rs')
    (work/'main.rs').write_text('#![allow(dead_code)]\n'+(work/'main.rs').read_text())
    shutil.copy(work/'unicode.rs',work.parent/'output_unicode.rs')
    cmd=['cargo','run','--offline','--locked','--profile','test','-p','exact-static-web','--example']
    data=run(*cmd,'output_harvest',cwd=tree)
    assert run(*cmd,'output_unicode',cwd=tree)==P('unicode.lsrk').read_text()
    import collisions
    collisions.prepare(work,rust)
    data+=run(*cmd,'output_harvest',cwd=tree)
    local=''.join(l.rstrip('\n')+('-' if l.endswith(' \n') else '')+'\n' for l in data.splitlines(True) if l.startswith('local_'))
    data=''.join(l for l in data.splitlines(True) if not l.startswith('local_'))
    if record:P('oracle/local-cases').write_text(local)
    assert local==P('oracle/local-cases').read_text(),'Local cases differ'
    if record:P('oracle/vectors').write_text(data)
    assert data==P('oracle/vectors').read_text(), 'Rust vectors differ'
    import schedule
    schedule.prepare(work,rust)
    order=run(*cmd,'output_harvest',cwd=tree)
    if record:P('oracle/schedules').write_text(order)
    assert order==P('oracle/schedules').read_text(), 'Rust job order differs'
    shutil.rmtree(work)
    (work.parent/'output_unicode.rs').unlink()
