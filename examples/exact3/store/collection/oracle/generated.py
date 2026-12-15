"""Run generated inputs through the pinned decoders and the K replay predicates."""
from pathlib import Path
import shutil


def compare(s,stock,laser,run,src,test):
    native=s/'native'
    cases=['read','cover','origin','shape','paged','job','head','decode','locator','cut_read','cli','probe_tag']
    for name in cases:
        sig='fn col_case_'+name+'('
        assert test.count(sig)==1,name
        test=test.replace(sig,'@export_abi\npub '+sig)
    module=s/'generated.lsrk'
    module.write_text(src+test)
    run(laser,'build',module,'--release','--lean','--target=native64','--emit-abi',native,
        '--static-lib',native/'libgenerated.a',log='generated-build.log')
    results={}
    for package,folder,original,title in [('exact-collection','collection','harvest','decode'),
                                         ('exact-store-file-host','file-host','worker','args')]:
        ex=stock/'store'/folder/'examples'
        code=(ex/(original+'.rs')).read_text()
        start=code.index('fn vector(')
        stop=code.index('\n}',start)+2
        code=code[:start]+code[stop:]
        code=code.replace('fn main() {','fn fixed() {')
        if folder=='collection':
            records=(ex.parent/'src/origin/records.rs').read_text()
            (ex/'catalog.inc').write_text(records[records.index('pub(super) fn catalog('):records.index('/// What a point')])
            code+='\nmod installed {\n'+Path('oracle/generate_catalog.rs').read_text()+'\n}\n'
            space=(ex.parent/'src/served_page/space.rs').read_text()
            decoding=space[space.index('let space = key\n'):space.index('let mut deletes = Vec::new();')]
            generated=Path('oracle/generate_space.rs').read_text().replace('/*decode*/',decoding)
            code=code.replace('mod space;', 'mod space;\nmod retired {\n'+space[space.index('use crate::'):]+generated+'\n}')
            private=(ex/'private.inc').read_text()
            private=private.replace('mod decisions {','mod decisions {\n'+Path('oracle/generate_reclaim.rs').read_text())
            (ex/'generated_private.inc').write_text(private)
            for part in ['job','primary','private','positions']:
                code=code.replace('include!("'+part+'.inc");','include!("'+part+'.inc");\n'+
                                  Path('oracle/generate_'+part+'.rs').read_text())
            code=code.replace('include!("private.inc");','include!("generated_private.inc");')
        else:
            code=code.replace('include!("drive_case.inc");','include!("drive_case.inc");\npub fn check(args: Vec<String>){ cli(args) }')
        code+='\n'+Path('oracle/generate.rs').read_text()+'\n'+Path('oracle/generate_'+title+'.rs').read_text()
        shutil.copyfile(native/'generated.rs',ex/'k.inc')
        name='compare_'+title
        (ex/(name+'.rs')).write_text(code)
        if folder=='file-host' and name not in (ex.parent/'Cargo.toml').read_text():
            with (ex.parent/'Cargo.toml').open('a') as f:
                f.write(f'\n[[example]]\nname="{name}"\npath="examples/{name}.rs"\n')
        flags=['--features','profile-reads'] if folder=='file-host' else []
        run('cargo','rustc','--offline','--locked','--release','-p',package,*flags,'--example',name,'--',
            '-L',native,'-l','static=generated',cwd=stock,log=name+'-build.log')
        import os
        output=run(Path(os.environ['CARGO_TARGET_DIR'])/'release/examples'/name,cwd=stock,log=name+'.log')
        for line in output.splitlines():
            entry,number=line.split()
            assert entry not in results and int(number)>=1000000
            results[entry]=int(number)
    assert set(cases)-{'probe_tag'}<=results.keys()
    return results
