"""Expose pending Rust producers only inside a marked workspace."""
from pathlib import Path

adapter = Path(__file__).resolve().parent

def install_calls(source, dest):
    lib = (source/'lib.rs').read_text()
    stock = []
    # Copy the single unresolved-use producer without its surrounding driver.
    use = lib[lib.index('    if let Some(u) = file.uses.first() {',lib.index('pub fn compile(src:')):]
    use = use[:use.index('    compile_file(file, None)')]
    lib += '\nfn vocabulary_use(file: &File) -> Result<(), CompileError> {\n'+use+'    Ok(())\n}\n'
    for name, args, ref, result in [
        ('compile','None, Some(src), false, false',
         '(original::compile(src).map(|plan| (plan,None)).map_err(Vec::from), Vec::new())',
         '.0.map(|r|r.0).map_err(|rows| <[CompileError;1]>::try_from(rows).unwrap().into_iter().next().unwrap())'),
        ('compile_path_source_all','Some(path), Some(src), false, mapped',
         '(original::compile_path_source_all(path, src, mapped),Vec::new())','.0'),
        ('compile_path_all_warned','Some(path), None, true, mapped',
         'original::compile_path_all_warned(path, mapped)',''),
        ('compile_path_all','Some(path), None, false, mapped',
         '(original::compile_path_all(path, mapped),Vec::new())','.0'),
    ]:
        start=lib.index('pub fn '+name+'(')
        opening=lib.index('{',start)+1
        end=lib.index('\n}',opening)
        stock.append(lib[start:end+2])
        lib=lib[:opening]+'\n    vocabulary_observe::run('+args+', || '+ref+')'+result+lib[end:]
    lib+='\nmod vocabulary_driver;\nmod vocabulary_observe;\n#[path = "vocabulary_reference.rs"] mod original;\n'
    (dest/'vocabulary_reference.rs').write_text('use super::*;\n'+'\n'.join(stock)+'\n')
    (dest/'lib.rs').write_text(lib)
    # Stage 11 returns the joined errors, unsorted ranks and the syntax
    # refusal flag. Leave the other users of lowered.rs untouched.
    lower = (source/'lowered.rs').read_text()
    raw = lower[lower.index('fn compile_path_lowered('):]
    raw = raw[:raw.index('    // A warning about a program')]
    raw = raw.replace('fn compile_path_lowered(', 'pub(super) fn vocabulary_lower(')
    raw = raw.replace("mut mode: PathMode<'_>,","syntax: &mut bool,")
    raw = raw.replace('Result<(LoweredPlan, Option<SourceMap>), Vec<CompileError>> {',
                      'Result<(Plan, Option<SourceMap>), Vec<CompileError>> {\n    let mut mode = PathMode::Compile(ComponentTier::Frames);')
    raw += '''    *syntax = !refused.errors.is_empty();
    if let Some(dst) = warned { *dst = own; }
    refused.join(compiled).map(ordinary)
}
'''
    (dest/'lowered.rs').write_text(lower+'\n'+raw)
    # Attach an independent observer only to the isolated supplementary run.
    transport=(adapter/'driver.rs').read_text()
    assert transport.count('    mapped: bool,\n) -> Warned')==1
    transport=transport.replace('    mapped: bool,\n) -> Warned',
        '    mapped: bool,\n    mut trace: Option<&mut Vec<[u32; 4]>>,\n) -> Warned')
    line='        let stage = dst[0];'
    assert transport.count(line)==1
    transport=transport.replace(line, line+'''
        if let Some(log) = trace.as_deref_mut() {
            log.push([stage, dst[3], dst[7], dst[8]]);
            // A successful K call normally publishes a plan. The isolated
            // control replaces that publication before the observer sees it.
            if stage==0 && matches!(std::env::var("VOCAB_TURN_FAULT").as_deref(),
                                     Ok("mark") | Ok("discard")) {
                return (Err(Vec::new()), Vec::new());
            }
            if n>9 && std::env::var("VOCAB_TURN_FAULT").as_deref()==Ok("id") {
                dst[10] ^= 1;
            }
        }''')
    (dest/'vocabulary_driver.rs').write_text(transport)
    (dest/'vocabulary_observe.rs').write_bytes((adapter.parent/'observe.rs').read_bytes())
