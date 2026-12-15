from check import work,root,run,rust,report
import re, shutil

def generate(libs,scene):
    tables=(rust/'engine/core-plan/src/native_tables.rs').read_text()
    lookup=tables[tables.index('#[derive(Default)]\npub struct CommandTargets'):tables.index('#[cfg(exact_native)]\nmod rows')]
    ac=tables[tables.index('    fn autocomplete('):tables.index('    pub(super) fn viewport(')]
    def item(name):
        return re.search(r'(?ms)^([ \t]*)fn '+name+r'\(.*?^\1\}',tables)[0]+'\n'
    choices=''.join(item(n) for n in ('closedby_value','grabber','part_value','viewport_cover'))
    (work/'leaves.rs').write_text(lookup+ac+choices)
    txt=scene.read_text()
    vocab=txt[txt.index('pub fn native_command('):txt.index('pub fn uikit_style(')]
    (work/'vocabulary.rs').write_text(vocab[:vocab.rindex('///')])
    shutil.copyfile(root/'oracle/generate.rs',work/'generate.rs')
    shutil.copyfile(root/'oracle/adapter/commands.rs',work/'commands.rs')
    args=[]
    for name in ['exact_core_plan','exact_plan','exact_schema']:
        args+=['--extern',f'{name}={libs[name]}']
    run(2,'rustc','--edition=2024','--cfg','exact_native','-O','@paths.args',*args,
        '-Lnative=native','-lstatic=native','generate.rs')
    log=run(2,'./generate',seed='607a8d44')
    stats=dict((k,int(v)) for k,v in re.findall(r'(\w+) (\d+)(?= |\n)',log))
    assert stats['generated']>=1000000
    report['rungs']['2'][-1].update(stats)
