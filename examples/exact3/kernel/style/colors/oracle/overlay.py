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
            result=remove(result,'#[derive(Debug, Clone, Default)]','pub use marks::')+adapter+(here/'values.rs').read_text()
        elif name=='profiled':
            result=original[:original.index('/// A declared profile')]+adapter
        elif name=='wide/reclaim':
            mark=original[original.index('/// The slots one holder'):original.index('impl std::fmt::Debug for WideMark')]
            result=(here/'table.rs').read_text()+mark+adapter
        else:
            result=original.replace('StyleCodec, StyleId','StyleId').replace('use std::sync::LazyLock;', '')
            result=remove(result,'impl Colors for Paint {','impl Colors for RowValue')
            result=remove(result,'/// The rows whose values','/// Replace each wide')
            result=remove(result,'impl Settle for ColorValue {','impl<T: Settle> Settle for Option<T>')+adapter
        p.write_text(result)
