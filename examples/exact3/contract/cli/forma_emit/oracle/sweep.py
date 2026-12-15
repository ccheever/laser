"""Build a standalone optimized oracle from the pinned private parser bodies."""
import stage, shutil

def build(work):
    def span(file,a,b):
        s=file.read_text()
        return s[s.index(a):s.index(b,s.index(a))]
    css=stage.source/'forma_import_css.rs'
    lower=stage.rust/'contract/lower/src/var_tokens.rs'
    lex=stage.rust/'forma/src/lex.rs'
    text=['use std::path::{Path,PathBuf};',
        'mod exact_forma {',span(lex,'pub(crate) fn is_ident','#[cfg(test)]'),'}',
        'mod contract_lower { pub mod var_tokens {',
        '#[derive(Debug, PartialEq)]',span(lower,'enum Why','/// The first refusal in a value'),
        span(lower,'pub fn whole_var','/// '+chr(96)+'text'+chr(96)+' with each'),
        span(lower,'fn calls(text:',"/// A row's refusal"),'}}',
        span(css,'fn importance',"/// The source's name"),
        span(stage.source/'forma_export.rs','pub fn baselines','/// A directory').replace('exact_forma::export::BASELINES','"forma-dtcg"')]
    outputs=['[Some(target),Some(input),out.map(|p|p.into_os_string().into_string().unwrap()),None]',
             '[Some(kind),Some(input),out,None]', '[Some(kind),Some(source),app,prefix]',
             '[None,source.into_os_string().into_string().ok(),app.map(|p|p.into_os_string().into_string().unwrap()),None]']
    for (mod,(stop,_)),value in zip(stage.commands.items(),outputs):
        part=span(stage.source/(mod+'.rs'),'pub fn run(args:',stop).split('{',1)[1]
        part=part.replace('eprintln!("{USAGE}");','').replace('println!("{USAGE}");','')
        part=part.replace('ExitCode::SUCCESS','Err(1)').replace('ExitCode::from(2)','Err(2)')
        text.extend(['fn '+mod+'(args:&[String])->Result<[Option<String>;4],u32>{',part,'Ok('+value+')}'])
    (work/'original.rs').write_text('\n'.join(text))
    shutil.copyfile(stage.adapter/'packet.rs',work/'packet.rs')
    shutil.copyfile(stage.root/'sweep.rs',work/'sweep.rs')
