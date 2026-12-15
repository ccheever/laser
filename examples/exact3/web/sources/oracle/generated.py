"""Use the exact direct Cargo dependencies selected for the Rust oracle."""
from pathlib import Path
import json

def check(root,work,run):
    def block(file, start, end='\n}'):
        data=(root/'web/src'/file).read_text()
        pos=data.index(start)
        return data[pos:data.index(end,pos)+len(end)]
    source=work/'generated.rs'
    source.write_text('\n'.join([
        (work/'pages.rs').read_text().replace('fn main()', 'fn original_vectors()').replace('mod routes {','mod routes { pub(super) fn enabled(_: &super::shapes::Plan)->bool {false}').replace('mod exact_plan {', 'mod exact_plan { pub type StrId=u32; pub use plan_oracle::Value;'),
        'mod sanitize {', block('sanitize.rs','pub fn escape_inline_script('),'}',
        block('resource.rs','pub(crate) fn quote('),
        block('sources.rs','#[derive(Clone, Copy, Debug)]\npub(crate) enum Carrier'),
        block('sources.rs','pub(crate) fn carrier('),
        block('sources.rs','fn template('),
        # A one-string row is all selected reads from the plan.
        "struct Plan<'a>(&'a str); impl Plan<'_> {fn str(&self,_:u32)->&str {self.0}}",
        block('sources.rs','pub(crate) fn selected('),
        "mod requests {",Path('oracle/request_rows.rs').read_text(),
        block('sources.rs','pub(crate) enum Form'),
        block('sources.rs','pub(crate) const fn form('),
        block('sources.rs','fn member('),
        block('sources.rs','fn encode('),
        block('sources.rs','pub(crate) fn request('),'}',
        'mod shapes {',Path('oracle/shape_rows.rs').read_text(),
        block('sources.rs','pub(crate) enum Form'),
        block('sources.rs','pub(crate) const fn form('),
        block('sources.rs','pub(crate) fn decode('),
        block('sources.rs','fn decode_reply('),'}',
        'mod resource {pub(crate) use super::quote;}',
        'mod list_maximum { use super::shapes::Plan;use plan_oracle::TypesId;',
        block('list_maximum.rs','pub(crate) fn limit('),'}',
        block('sources.rs','pub(crate) fn value('),
        Path('oracle/value_inputs.rs').read_text(),
        Path('oracle/generated.rs').read_text()
    ]))
    deps=json.loads((work/'original/deps.json').read_text())
    args=work/'generated.args'
    args.write_text('\n'.join(deps)+'\n')
    run('rustc','--edition=2021','-O',source,'@'+str(args),'--extern',
        'web_sources_abi='+str(work/'libweb_sources_abi.rlib'),'-L',work,'-o',work/'generated',cwd=root)
    result=run(work/'generated')
    counts={key:int(n) for key,n in (line.split() for line in result.splitlines())}
    assert counts and min(counts.values())>=1_000_000
    print(counts,flush=True)
    return counts
