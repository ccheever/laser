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
    gen=stage.source/'forma_gen.rs'
    forma=stage.rust/'forma/src'
    text.extend([
        'mod css {',span(forma/'css.rs','pub const MAX_VALUE_BYTES','/// The id of a value'),' }',
        span(forma/'import/mod.rs','pub struct Block','/// The design\'s own role overrides'),
        span(css,'struct Token','pub fn run('),
        span(css,'struct Decl',"/// A declaration's value without"),
        'mod fe {', (stage.adapter/'width.rs').read_text(),'}',
        (stage.adapter/'pairs.rs').read_text(),
        (stage.adapter/'sheet.rs').read_text(),
        span(stage.root/'css.rs','fn cascade_answer','fn cascade_cases'),
        span(forma/'lib.rs','pub fn exports_names',"/// A value's fallback"),
        span(gen,'pub fn camel','/// One token as'),
        span(gen,'fn binding','/// The tokens a binding').replace('contract_lower::params::PREFIX','"param."'),
        'fn admit_names(names:Vec<&str>)->Result<(),String>{',
        span(gen,'let mut refused = Vec::new();','pub fn run(args:'),
        (stage.root/'cascade_bench.rs').read_text(),
        (stage.root/'million.rs').read_text()])
    seams=(stage.root/'seams.rs').read_text()
    seams=seams.replace('/*GEN_PATH*/',span(gen,'design.or_else(|| {',' else {'))
    seams=seams.replace('/*GEN_READ*/',span(gen,'.or_else(|e| match path.exists()', '.map_err(|e| vec!'))
    text.append(span(css,'struct Refusal','/// Every refusal of'))
    text.append((stage.adapter/'refusal_fields.rs').read_text().replace('crate::fe::packet','packet'))
    seams=seams.replace('/*WHOLE*/',span(css,'let whole = !app.tokens','let compiled ='))
    seams=seams.replace('/*OVERLAY*/',span(css,'whole && path.is_file()', ' {'))
    seams=seams.replace('/*RETRY*/',span(css,'let (mut dropped, mut outside)', 'if !dropped.contains'))
    seams=seams.replace('/*DONE*/',span(css,'!dropped.contains',' {'))
    seams=seams.replace('/*RETAIN*/',span(css,'let mut k = 0;', '\n    };\n    let say_refused'))
    text.extend([span(stage.source/'forma_import.rs','fn read_source(path:', 'fn import_json').replace('fn read_source','fn reference_source'),
        (stage.adapter/'parts.rs').read_text(),
        (stage.adapter/'walk.rs').read_text().replace('crate::fe::',''),
        (stage.root/'parts.rs').read_text(),
        (stage.root/'walk.rs').read_text()])
    text.append(seams)
    # Benchmark up to the native result, before the oracle serializes it.
    retry=seams[seams.index('fn turn_answer('):seams.index('    let mut bytes=String::from(if done')]
    adapted=(stage.adapter/'admission.rs').read_text()
    retry=retry.replace('fn turn_answer(', 'fn retry_original(').replace(' -> String {',' -> Retry {')
    text.extend([retry,'(!done,tokens,outside,refused) }',
        span(stage.adapter/'call.rs','pub fn call(', 'pub fn text(').replace('crate::fe::',''),
        adapted[adapted.index('fn next_css('):].replace('crate::fe::',''),
        (stage.root/'retry_bench.rs').read_text()])
    (work/'original.rs').write_text('\n'.join(text))
    shutil.copyfile(stage.adapter/'packet.rs',work/'packet.rs')
    shutil.copyfile(stage.root/'sweep.rs',work/'sweep.rs')
