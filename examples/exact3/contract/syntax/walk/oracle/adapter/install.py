from pathlib import Path
from project import project
import os,shutil
here=Path(__file__).parent
root=Path(os.environ['RUST_TREE'])
import sys
if not Path('work').exists():
    shutil.copytree(root,'work',symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
src=Path('work/contract/syntax/src')
orig=root/'contract/syntax/src'
audit=(here/'audit_tests.rs').read_text()
if sys.argv[1:]==['stock']:
    # The unmodified Rust files plus the adapter's own in-crate tests.
    (src/'spans.rs').write_text((orig/'spans.rs').read_text()+'\n'+audit)
    (src/'walk.rs').write_text((orig/'walk.rs').read_text())
    sys.exit()
walk=(orig/'walk.rs').read_text()
header='#![allow(dead_code,unused_variables,missing_docs)]\n'
(src/'walk.rs').write_text(header+project()+'\n'+(here/'lists.rs').read_text()+(here/'walk.rs').read_text()+'\n'+walk[walk.index('#[cfg(test)]'):])
from locations import generate
imports=(orig/'spans.rs').read_text().split('/// Visit every')[0]
leaves='''String Box<str> bool f64 u16 u32 usize BinOp IdCarrier StateComparison LayoutOperand UnOp TaskKind MutationMode TapForm PropertyKind ParamValue ModuleKind Consequence CollectionOp RouteParamKindAst SourceProfile OutcomeVariant MatchPattern crate::members::Splice crate::FetchFailure crate::CallFailure crate::MidiStep DesignSource'''.split()+['[u16;2]',"&'static str"]
leaf=''.join('impl VisitSpans for '+t+'{fn visit_spans(&mut self,_:&mut impl FnMut(&mut Span)){assert_eq!(requests(0).next(),None)}}\n' for t in leaves)
(src/'spans.rs').write_text(header+'#![allow(unused_mut)]\n'+imports+generate()+'\n'+(here/'spans.rs').read_text()+'\n'+leaf+'\n'+audit)
