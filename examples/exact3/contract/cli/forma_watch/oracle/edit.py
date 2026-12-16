"""Join the published Forma edit request operations for the server adapter."""
from pathlib import Path
root=Path(__file__).resolve().parents[2]/'forma_edit'
def k_source():
    shared=(root/'contract.lsrk').read_text()
    window=shared[shared.index('fn cli_fe_window('):]
    return '\n'+window+'\n'.join((root/name).read_text() for name in ['packet.lsrk','ops.lsrk','requests.lsrk'])
def attach(src):
    ad=root/'oracle/adapter'
    # Embed the producer's forwarding shims locally in the consuming module.
    # No other command or caller of forma_ops is redirected by this trial.
    p=src/'forma_scrub.rs'
    s=p.read_text().replace('use super::{diagnostic, files_json, seen_files, Server, Snapshot};','use super::{diagnostic, Server, Snapshot};\nuse exact_forma::Op;')
    s=s.replace('crate::forma_ops::parse_ops(', 'parse_ops(')
    s+='\n'+(ad/'ops.rs').read_text()+'\n'+(ad/'requests.rs').read_text()
    p.write_text(s.replace('crate::fe::','crate::fw::'))
    with (src/'main.rs').open('a') as f:
        f.write('\n#[allow(dead_code)] mod fe_packet {\n'+(ad/'packet.rs').read_text()+(ad/'reader.rs').read_text()+'\n}\n')
