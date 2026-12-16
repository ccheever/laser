def references(rust, work):
    src=rust/'contract/cli/src'
    schema=(src/'manifest/schema.rs').read_text()
    reader=(src/'manifest.rs').read_text()
    start=reader.index('errors\n                .iter()',reader.index('pub(crate) fn read_with_source_in'))
    stop=reader.index('.join("\\n")',start)+len('.join("\\n")')
    (work/'pattern_reference.rs').write_text(
        schema[schema.index('fn split_leading_negative_lookahead'):schema.index('#[cfg(test)]',schema.index('fn pattern_regex'))]
        +"struct Issue<'a>{file:&'a Path,pointer:String,remedy:String}\n"
        +"fn reference(errors: Vec<Issue<'_>>)->String{"+reader[start:stop]+"}\n")
    tables=(src/'strings.rs').read_text()
    flat=tables[tables.index('    let json: serde_json::Value ='):tables.index('/// `language(-subtag)*`')]
    (work/'table_reference.rs').write_text(
        'use std::collections::BTreeMap;\n'
        +tables[tables.index('fn base_missing'):tables.index('/// The tables,')]
        +'fn flat_table(bytes:&[u8])->Result<BTreeMap<String,String>,String>{\n'+flat)
