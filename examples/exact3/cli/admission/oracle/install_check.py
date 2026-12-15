def replace(s,start,end,new):
    a=s.index(start)
    b=s.index(end,a)
    return s[:a]+new+s[b:]

def install(oracle,target):
    adapter=oracle/'adapter'
    text=target.read_text()
    text=replace(text,'fn diag_id_for(', 'fn to_diag_fix(', (adapter/'input.rs').read_text()+'\n')
    text=replace(text,'    if request.flag("overlays-stdin") {','        session = match overlays::read(','''    let (mode, chosen)=check_input(request);
    if mode==0 {
        return Outcome::refused(vec![Diagnostic::new(ids::CLI_ARGUMENT_MALFORMED,chosen)]);
    }
    if mode==3 {
''')
    text=text.replace('if request.flag("grammar-textmate") {','if mode==1 {')
    text=text.replace('if request.flag("grammar-treesitter") {','if mode==2 {')
    text=replace(text,'    let target = request\n        .string("stdin-as")','    let path = request.cwd.join(target);','    let target = chosen.as_str();\n')
    text=text.replace('if request.flag("overlays-stdin") {','if mode==3 {')
    text=text.replace('if request.flag("stdin") {','if mode==4 {')
    text=replace(text,'fn read_bounded_stdin<','#[cfg(test)]',(adapter/'read.rs').read_text()+'\n')
    target.write_text(text)
    overlay=target.with_name('check_overlays.rs')
    text=overlay.read_text()
    overlay.write_text(text[:text.index('pub(super) fn read(')]+(adapter/'overlays.rs').read_text())
