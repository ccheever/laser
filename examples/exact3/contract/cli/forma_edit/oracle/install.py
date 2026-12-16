from stage import *
import hashlib
ad=here/'adapter'
def replace(module,name,code):
    p=src/('forma_'+module+'.rs')
    s=p.read_text()
    start=s.index('fn '+name+'(')
    start=s.rindex('\n',0,start)+1
    end=s.index('\n}',start)+2
    p.write_text(s[:start]+code+s[end:])
def install():
    stage()
    (src/'fe_packet.rs').write_text((ad/'packet.rs').read_text()+(ad/'reader.rs').read_text()+(ad/'keys.rs').read_text())
    shutil.copy(work/'abi/forma_edit.rs',src/'fe.rs')
    import seams
    seams.install()
    archive=work/'libforma_edit.a'
    digest=hashlib.sha256(archive.read_bytes()).hexdigest()
    with (src/'main.rs').open('a') as f:
        f.write('\nmod fe_packet;\nmod fe;\n// '+digest+'\n')
    (tree/'contract/cli/build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("FE_LIB"));println!("cargo:rustc-link-lib=static=forma_edit");}\n')
    for name in ['optional','required','seen_files','files_json']:replace('ops',name,'')
    with (src/'forma_ops.rs').open('a') as f:f.write((ad/'requests.rs').read_text())
    p=src/'forma_ops.rs'
    p.write_text(p.read_text().replace('contract_lower::params::Resolver::new','FeResolver::new')+(ad/'resolver.rs').read_text())
    # Capture appends the same projection to stock Rust, without an ABI.
    # Replace only the linked adapter's style query.
    comment=(ad/'commented.rs').read_text()
    find='f.styles.iter().find(|s|s.name==k.0)'
    assert comment.count(find)==1
    comment=comment.replace(find,'crate::fe_packet::FeKeys::style(f,&k.0)')
    replace('history','commented',(ad/'state_projection.rs').read_text().replace('state_projection','history_projection')+comment+(ad/'comment_query.rs').read_text())
    replace('history','pairs',(ad/'pairs.rs').read_text())
    replace('ops','parse_ops',(ad/'ops.rs').read_text())
    p=src/'forma_ops.rs'
    s=p.read_text()
    p.write_text(s[:s.index('    let parsed: std::collections::HashMap')]+(ad/'spelling.rs').read_text()+s[s.index('\n}',s.index('    let parsed: std::collections::HashMap')):])
    p=src/'forma_contract.rs'
    s=p.read_text()
    i=s.index('    for (path, before, _) in snap.iter().filter',s.index('pub(crate) fn plan('))
    p.write_text(s[:i]+(ad/'plan.rs').read_text()+s[s.index('    if written.is_empty()',i):])
    replace('contract','owned_kept',(ad/'owned.rs').read_text())
    replace('contract','file_of',(ad/'declarations.rs').read_text()+(ad/'file_of.rs').read_text())
    replace('contract','files',(ad/'files.rs').read_text())
    replace('contract','state_edit',(ad/'state_projection.rs').read_text()+(ad/'state.rs').read_text())
    replace('contract','split',(ad/'split.rs').read_text())
    replace('contract','set_row','')
    s=p.read_text().replace('pub(crate) enum ContractOp','enum WireOp')
    s=s[:s.index('impl ContractOp')]+(ad/'frozen.rs').read_text()+s[s.index("/// The app's own"):]
    i=s.index('pub(crate) fn edit(')
    s=s[:i]+s[i:].replace('match op {','match &op.wire() {',1).replace('ContractOp::','WireOp::').replace('WireOp::RemoveParam { component, name } = op','WireOp::RemoveParam { component, name } = &op.wire()')
    i=s.index('        let design_text = planned')
    j=s.index('        let set: Vec<String>',i)
    s=s[:i]+"""        let path=std::iter::once(design);
        let proposed=crate::fe_packet::FeKeys::find(planned.files.iter().map(|v|v.0.as_str()),path.clone(),false);
        let design_text=planned.files.get(proposed[0] as usize).map(|v|v.1.clone());
        let design_now=design_text.clone().or_else(||{
            let held=crate::fe_packet::FeKeys::find(snap.iter().map(|v|v.0.as_str()),path,false);
            snap.get(held[0] as usize).map(|v|v.1.clone())
        });
"""+s[j:]
    i=s.index('    for (path, after) in written {')
    s=s[:i]+"""    let original=crate::fe_packet::FeKeys::find(snap.iter().map(|v|v.0.as_str()),written.iter().map(|v|v.0.as_str()),false);
    for ((path,after),id) in written.into_iter().zip(original) {
        let before=&snap[id as usize].1;
"""+s[s.index('        let back = inverse',i):]
    i=s.index('            // A param added or removed alone')
    s=s[:i]+(ad/'diagnostic.rs').read_text()+s[s.index('            return Err(refused);',i):]
    p.write_text(s)
    replace('contract','string_literal',(ad/'literal.rs').read_text())
    shutil.copy(ad/'params.rs',src/'forma_param_lines.rs')
    for module,file,names in [('history','history','scan border overlap'),('contract','lines','depth inverse restore file_diff'),('rows','rows','value_range')]:
        for name in names.split():replace(module,name,'')
        with (src/('forma_'+module+'.rs')).open('a') as f:f.write((ad/(file+'.rs')).read_text())
    replace('history','state_edits',(ad/'history_rows.rs').read_text()+(ad/'compare.rs').read_text())
    p=src/'forma_history.rs'
    s=p.read_text()
    s=s[:s.index('struct Read {')]+"""struct SyntaxLoan {
    styles: crate::fe_packet::FeKeys,
    rows: Vec<(Key, Lit, bool)>,
    rest: String,
}
"""+s[s.index("/// A line's parentheses"):]
    s=s.replace('Result<Read, String>', 'Result<SyntaxLoan, String>').replace('Ok(Read {','Ok(SyntaxLoan {')
    s=s.replace('            spread: Vec::new(),','').replace('    let mut spread = Vec::new();','')
    start=s.index('            rows.push((')
    stop=s.index('            // The row',start)
    row=s[start:stop].replace('Lit::of(&a.value, &line),','Lit::of(&a.value, &line), end > at,')
    s=s[:start]+"            let end=history_end(&lines,at)?;\n"+row+s[s.index('            for l in &mut lines[at..=end]'):]
    s=s.replace('rows, rest, spread','rows, rest')
    s=s[:s.index('            let edits: Vec<Value> = state_edits')]+"""            let (changed,stream)=state_edits(&a,&b);
            let edits: Vec<Value> = stream.map(|(_,edit)|edit.json()).collect();
"""+s[s.index('            let mut out = json!({"file": file, "edits": edits})'):]
    s=s.replace('let edits = state_edits(&a.rows, &b.rows);','let (changed,edits)=state_edits(&a,&b);')
    s=s.replace('if a.rest != b.rest {','if changed {').replace('if edits.is_empty() {','if edits.bytes.is_empty() {')
    assert s.count('if changed {')==2 and 'spread.contains' in s
    s=s.replace('            rows: Vec::new(),','            rows: Vec::new(), styles: Default::default(),',1)
    s=s.replace('Ok(SyntaxLoan { rows, rest })','Ok(SyntaxLoan { rows, rest, styles })')
    i=s.index('    for (i, style) in file.styles.iter().enumerate()')
    s=s[:i]+"""    let mut styles=crate::fe_packet::FeKeys::default();
    for style in &file.styles {styles.push(style.name.as_bytes(),styles.len().try_into().unwrap())}
    let first=styles.resolve(styles.len(),false,false);
    for (i,style) in file.styles.iter().enumerate() {
        if first[i] as usize!=i {
"""+s[s.index('            return Err(format!("{which} declares',i):]
    s=s.replace('let today = match read(', 'let mut today = match read(')
    i=s.index('    let styles: Vec<String> = contract_syntax::parse(current)')
    s=s[:i]+"""    let style_start=today.styles.len();
    for ((name,_,_),_,_) in a.rows.iter().chain(&b.rows) {today.styles.push(name.as_bytes(),0)}
    let styles=today.styles.resolve(style_start,false,false);
"""+s[s.index('    let mut unsets:',i):]
    s=s.replace('    for edit in edits {','    for (source,edit) in edits {')
    i=s.index('    for (file, before, after) in pairs(request)? {',s.index('pub fn revert_plan('))
    s=s[:i]+"""    let versions=pairs(request)?;
    let found=crate::fe_packet::FeKeys::find(now.iter().map(|v|v.0.as_str()),versions.iter().map(|v|v.0.as_str()),false);
    for ((file,before,after),index) in versions.into_iter().zip(found) {
        let current=now.get(index as usize).map(|v|&v.1);
"""+s[s.index('        if file.ends_with',i):]
    i=s.index('        let params: std::collections::HashSet')
    s=s[:i]+"""        let params=crate::fe_packet::FeKeys::find(today.params.iter().map(|p|p.name.value.as_str()),
            r.ops.iter().map(|op|match op{exact_forma::Op::SetParam{name,..}=>name.as_str(),_=>""}),false);
        for (op,param) in r.ops.iter().zip(params) {
"""+s[s.index('            if let exact_forma::Op::SetParam',i):]
    s=s.replace('!params.contains(name.as_str())','param==u32::MAX')
    p.write_text(s[:s.index('        let now = today')]+(ad/'revert.rs').read_text()+s[s.index('    // The unsets together'):])
    replace('rows','plain','')
    replace('rows','attr_at',(ad/'attributes.rs').read_text())
    p=src/'forma_rows.rs'
    s=p.read_text().replace('all[r.line as usize - 1].replace_range(from..close, &r.value);','rewrite(&mut all[r.line as usize - 1],from,close,&r.value);').replace('all[a.span.line as usize - 1].replace_range(from..close, value);','rewrite(&mut all[a.span.line as usize - 1],from,close,value);')
    i=s.index('    let decl = file',s.index('pub(crate) fn style_row('))
    s=s[:i]+"""    let decl=crate::fe_packet::FeKeys::style(&file,style)
"""+s[s.index('        .ok_or_else(|| format!("no `style',i):]
    s=s[:s.index('    // The row, or the shorthand')]+'''    let a=style_attribute(decl,row)
'''+s[s.index('        .ok_or_else(|| Refusal::at(format!("`style'): ]
    s=s.replace('contract_lower::tags::rows(&bare(property))','fe_styles(&bare(property))')
    assert s.count('rewrite(&mut all')==2
    s=s[:s.index('    if property != row')]+(ad/'row_check.rs').read_text()+s[s.index('\n}',s.index('    if property != row')):]
    s=s[:s.index('    let digest = contract::plan_digest')]+(ad/'order.rs').read_text()+s[s.index('    let newline = text.ends_with'):]
    s=s[:s.index('    let mut order: Vec<&&AtRow>')]+s[s.index('    for r in order {'):]
    p.write_text(s)
if __name__=='__main__':install()
