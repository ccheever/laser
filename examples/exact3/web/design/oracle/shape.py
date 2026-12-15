from stage import root, work
import subprocess, shutil

def harvest_shape(tokens):
    (work/'shape_methods.rs').write_text(tokens[:tokens.index('/// A host')])
    adapter=(root/'oracle/adapter/bridge.rs').read_text()
    decisions=adapter[adapter.index('fn design_refused'):]
    decisions+='\nfn token(original:&Shape,edited:&Shape,target:&Target,name:&str)->Result<i32,String>{\n'
    decisions+=tokens[tokens.index('    if original.environment'):tokens.index('    let mut table = serde_json::json!({"styles":census.styles')]
    decisions+='Ok(if reopen {2} else {sheet.is_some() as i32})\n}\n'
    decisions+='fn source(original:&Shape,shape:&Shape)->Result<i32,String>{\nlet same=original.same_scripts(shape);\n'
    decisions+=tokens[tokens.index('        let scheme_changed'):tokens.index('        let mut table = serde_json::json!({"styles":candidate.styles')]
    decisions+='Ok(sheet.is_some() as i32)\n}\n'
    (work/'decisions.rs').write_text(decisions)
    shutil.copyfile(root/'oracle/shape.rs',work/'shape.rs')
    subprocess.run(['rustc','--edition=2021','-O','shape.rs'],cwd=work,check=True)
    return subprocess.check_output(['./shape'],cwd=work)

def decisions():
    rows=(root/'oracle/shape.tsv').read_text().splitlines()
    for i in range(0,len(rows),9):
        body=[f'pub fn test_web_design_shape_{i}() -> bool:']
        for row in rows[i:i+9]:
            op,bits,sheet,value=row.split('\t')
            if op=='3':
                kind=f'web_design_pair_color(count: {bits}, covered: {str(sheet=="1").lower()})'
                expr=f'web_design_prepare_token_edit(changes: 0, sheet: {kind}, dial: false, delta: true, pair: true)'
            else:
                a=f'web_design_sheet_change(count: 1, keys_equal: {str(sheet!="2").lower()}, equal: {str(sheet=="0").lower()})'
                if op=='0':
                    expr=f'web_design_prepare_source(changes: {bits}, sheet: {a}, delta: false)'
                else:
                    expr=f'web_design_prepare_token_edit(changes: {bits}, sheet: {a}, dial: {str(op=="2").lower()}, delta: false, pair: false)'
            body.append(f'if {expr}!={value}: return false')
        body.append('return true')
        yield '\n\t'.join(body)+'\n'
