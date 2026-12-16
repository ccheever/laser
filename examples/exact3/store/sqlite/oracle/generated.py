# Copy the stock byte predicates verbatim. Substitute memory only for
# file/SQL reads so the corpus doesn't need millions of temporary files.
native=(rust/'store/sqlite/src/native.rs').read_text()
kind=(rust/'store/sqlite/src/native/kind.rs').read_text()
def block(text,start,end):
    return text[text.index(start):text.index(end,text.index(start)+len(start))]
source=(here/'oracle/generated.rs').read_text()
source+=block(kind,'fn crc(','fn open(')
source+=block(kind,'fn incarnation_name(','fn incarnation(')
source+=block(kind,'const SELECTOR:', 'const UNIT:')
source+='fn log_name(name:&str)->bool { '+block(kind,'name\n            .strip_prefix','\n            && entry.file_type')+' }\n'
source+='fn selector(bytes:[u8;64], mut file: &[u8])->std::io::Result<bool>{\n'+block(kind,'    let header = bytes','fn incarnation_name')
source+=block(native,'const STAGED_JOURNAL:', 'const STAGED:')
source+=block(native,'const EDIT_ENTRIES:', 'const WAL_HEADER:')
source+=block(native,'fn small_edit(', 'fn checkpoint(')
source+=block(native,'const APPLICATION_ID:', '\n')+'\n'
source+=block(native,'fn damaged(', 'fn sqlite_refusal(')
source+=block(native,'fn identified(', 'fn store_version(')
source+='fn store_version(bytes:&[u8])->Result<Option<u32>,Refusal>{\n'+block(native,'    if !identified(&bytes)', 'fn validate_staging(')
source+='fn staged(bytes:&[u8],name:&str)->Result<(),Refusal>{\n'+block(native,'        // The staged journal','\n    }\n    Ok(())')+'\nOk(())}\n'
source+='fn read_epoch(value:Option<Vec<u8>>)->Result<(u64,u8),Refusal>{\n'+block(native,'    if let Some([bytes @', 'fn write_epoch(')
example=src.parent/'examples/generated.rs'
example.parent.mkdir(exist_ok=True)
example.write_text(source)
try:
    output=run('cargo','run','--offline','--locked','--release','-p','exact-store-'+crate,'--example','generated',cwd=work)
    generated=json.loads(output)
    assert generated['cases_per_entry']>=1_000_000 and generated['entries']
    evidence['generated']=generated
finally:
    example.unlink()
