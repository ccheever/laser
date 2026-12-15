"""Install each complete declaration in a scratch copy of contract-types."""
import shutil

def install(src,group,original_src):
    oracle=group/"oracle"
    for path in (oracle/"adapter").glob("*.rs"):shutil.copy(path,src)
    shutil.copy(oracle/"ca_input.rs",src)
    shutil.copy(oracle/"post_input.rs",src)
    with (src/"lib.rs").open("a") as f:f.write("\nmod ca; mod ca_input; mod post_input;\n")
    p=src/"tasks.rs"
    p.write_text('use super::{infer,Scope,Shapes,Sink,Ty,TypeError};\n'
                 'use contract_syntax::{Component,Expanded,Expr};\n'
                 'pub(crate) mod sequences;\ninclude!("ca_tasks.rs");\n')
    (src/"tasks/sequences.rs").write_text('use super::{infer,Scope,Shapes,Sink,TypeError};\n'
                 'use contract_syntax::Component;\ninclude!("../ca_sequences.rs");\n')
