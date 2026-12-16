from stage import *
import small,artifacts

def make(records):
    def text(module):
        return (rust/'contract/cli/src'/('forma_'+module+'.rs')).read_text()
    def struct(module,name):
        s=text(module)
        start=s.index('pub(crate) '+name)
        return '#[derive(Clone,Debug)]\n'+s[start:s.index('\n}',start)+2]+'\n'
    def body(module,names):
        return ''.join(small.body(module,name) for name in names.split())
    def ad(name):
        return (here/'adapter'/(name+'.rs')).read_text()
    parts=[
        'mod forma_rows {',struct('rows','struct AtRow'),'}',
        'mod forma_param_lines {use contract_syntax::params::ATTRIBUTES;',
        struct('param_lines','struct ParamLine'),body('param_lines','word line_of'),'}',
        'mod forma_contract { use super::*;',struct('contract','enum ContractOp'),
        'pub(crate) type Named = (Option<String>, ContractOp);',
        body('contract','split value set_row state string_literal'),'}',
        body('ops','optional required seen_files files_json'),
        'type Pair=(String,Option<String>,Option<String>);',body('history','pairs'),
        'mod fe_packet {',ad('packet'),ad('reader'),'}',
        'mod via { use super::*; type Named=(Option<String>,ContractOp);',
        struct('contract','enum ContractOp').replace('enum ContractOp','enum WireOp').replace('crate::forma_param_lines::ParamLine','param::ParamLine'),
        ad('frozen').replace('crate::forma_param_lines::','param::'),
        ad('requests'),ad('split'),ad('pairs').replace('fn pairs(','pub fn pairs('),
        'mod param {',ad('params').split('fn change(')[0],'}',
        'pub(crate) use param::line_of;', '}',
    ]
    (work/'wire_bodies.rs').write_text('\n'.join(parts))
    shutil.copy(here/'wire_sweep.rs',work)
    return artifacts.rustc('wire_sweep',records,['serde_json','contract_syntax'])
if __name__=='__main__':
    subprocess.run(make(artifacts.build()),cwd=work,check=True)
    subprocess.run(['./wire_sweep'],cwd=work,check=True)
