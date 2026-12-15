# Lift the setup expressions verbatim so changes to the fixtures are visible.
def fixtures(rust):
    src=(rust/"cli/governs/src/record.rs").read_text().split("const HEAD:")[1]
    result="{const HEAD:"+src.split("fn one")[0]
    for setup in src.split("let text = ")[1:]:
        result+='let text = '+setup.split("let r = one")[0]
        result+='cases.push(vec![("llp/1177-a-plan.rfc.md".into(),text)]);\n'
    pair=src.split('fn supersession_names_a_document_that_states_the_converse() {')[1]
    result+=pair.split('let r = Record::parse')[0]
    result+='cases.push(vec![("llp/1001-old.spec.md".into(),a.into()),("llp/1177-a-plan.rfc.md".into(),b)]);\n'
    result+='cases.push(vec![("llp/1001-old.spec.md".into(),a.into())]);\n'
    for name in ['1177-A.rfc.md','1005-a-plan.rfc.md']:
        result+=f'cases.push(vec![("llp/{name}".into(),HEAD.into())]);\n'
    for key in ["stub","late"]:
        result+=f'let {key} = '+src.split(f'let {key} = ')[1].split(';\n')[0]+';\n'
        result+=f'cases.push(vec![("llp/1177-a-plan.rfc.md".into(),{key}.to_string())]);\n'
    return result+'}'
