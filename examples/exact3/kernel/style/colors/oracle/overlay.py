from pathlib import Path
here=Path(__file__).parent
def apply(dest):
    root=dest/'kernel/style/src/style'
    for name in ['color_parse','profiled','wide','wide/marks','wide/reclaim']:
        p=root/(name+'.rs')
        original=p.read_text()
        adapter=(here/p.name).read_text()
        def remove(text,start,end):
            a=text.index(start)
            b=text.index(end,a)
            return text[:a]+text[b:]
        if name=='color_parse':
            result=adapter
        elif name=='wide':
            result=remove(original,'impl WideValue {','/// What this host')
            result=remove(result,'impl Values {','pub use marks::')+adapter+(here/'values.rs').read_text()
        elif name=='profiled':
            result=original[:original.index('/// `color(--name')]+adapter
            result=result.replace('const PROFILED_CAP: usize = 1024;','')
        elif name=='wide/reclaim':
            result=remove(original,'fn id(slot:', 'impl Table {')
            result=remove(result,'    next_holder: u64,','    holder_threads:')
            result=remove(result,'    next_batch: u64,','\n}').replace('    opened: HashMap<u64, u64>,','    opened: HashMap<u64, u64>,\n    state: [u64; 7],')
            result=remove(result,'        next_holder: 0,','        holder_threads:')
            result=remove(result,'        next_batch: 0,','    })').replace('        opened: HashMap::new(),','        opened: HashMap::new(),\n        state: [0; 7],')
            result=remove(result,'    fn available(','    fn holder_made(')
            result=remove(result,'    /// Intern `value`', '\n}')
            result=result.replace('t.live)', 't.state[1] as usize)').replace('t.refusals)', 't.state[2])')
            result=result.replace('t.stirred = true;', 't.event(2,0);')
            result=result.replace('t.next_batch += 1;', 'let token=t.event(4,0);').replace('(t.next_batch, t.interns + 1)', '(token, t.state[0]+1)')
            result+=(here/'table.rs').read_text()
            result=remove(result,'impl WideMark {','/// One holder of ids')+adapter
        else:
            result=remove(original.replace('StyleCodec, StyleId','StyleId'),'/// The rows whose values','pub fn coloured()')+adapter
        p.write_text(result)
