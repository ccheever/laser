"""Differential checks with the pinned CLI library and private Rust bodies."""
import json
from pathlib import Path
import re
import check as c
import extensions as extra


def section(text,start,end):
    at=text.index(start)
    return text[at:text.index(end,at+len(start))]


def function(text,name):
    return section(text,'fn '+name+'(', '\n}')+'\n}\n'


def admission():
    rust=(c.cli/'src/module_targets.rs').read_text()
    pf=(c.cli/'src/preflight.rs').read_text()
    wire=(c.oracle/'adapter/transport.rs').read_text()
    return '\n'.join([
        (c.oracle/'admission.rs').read_text(),
        'mod preflight { pub mod transport { use serde_json::Value;',
        section(wire,'pub(crate) struct Wire','    fn strings<'), '}}}',
        (c.oracle/'adapter/admission.rs').read_text(),
        section(rust,'#[derive(Clone, serde::Serialize, serde::Deserialize)]','/// The build-only package'),
        section(rust,'fn uses_clipboard_writer(', 'fn read_package_admission('),
        function(rust,'satisfies'),function(rust,'partial'),function(rust,'implemented'), function(rust,'portable_relative'), function(pf,'segment'),
    ])


def libraries():
    libs={}
    dirs=set()
    for line in (c.work/'reference.log').read_text().splitlines():
        if line.startswith('{'):
            event=json.loads(line)
            for path in event.get('filenames',[]):
                dirs.add(Path(path).parent)
                if path.endswith('.rlib') and event['profile']['opt_level']!='0':
                    libs[event['target']['name']]=path
    names=['contract','exact_plan','serde','serde_json','exact_module_schema','semver']
    return [*[a for n in names for a in ('--extern', n+'='+libs[n])],
            *['-Ldependency='+str(p) for p in sorted(dirs)]]


def run(name,count,refresh=False):
    stem=Path(name).stem
    rust=globals()[stem]()
    (c.work/(stem+'.rs')).write_text(rust)
    c.run(2,stem+'_link',['rustc','--edition=2024','-O','-Cpanic=abort','-Clto=thin','-Ccodegen-units=2',
                          stem+'.rs','--extern','cli_k=libcli_k.rlib',*libraries(),'-o',stem])
    output=c.run(2,stem+'_generated',['./'+stem,str(count)])
    lines=output.splitlines(keepends=True)
    observed=int(re.fullmatch(r'passed (\d+)\n',lines.pop())[1])
    assert observed==count
    if stem=='admission':
        lines.extend(leases())
        for line in lines:
            if not line.startswith('admission\t'): continue
            packet=bytearray.fromhex(line.split('\t')[1])
            root=list(children(packet,0))
            if packet[root[6]+4]==8 and list(children(packet,root[4])): break
        for item in [*children(packet,root[6]),root[3],root[4]]:
            malformed=packet.copy()
            malformed[item+4]=8
            lines.append('bad_admission\t'+malformed.hex()+'\t\t\n')
    path=extra.vectors(name)
    if refresh:
        path.write_text(''.join('\t'.join(x or '-' for x in line.rstrip('\n').split('\t'))+'\n' for line in lines))
    assert extra.vector_bytes(name)==''.join(lines).encode()
    c.evidence.setdefault('generated',{})[name]=dict(rounds=observed,fixed=len(lines))
    c.save()

def children(data,start):
    def end(pos):
        return pos+4+int.from_bytes(data[pos:pos+4],'little')
    item=start+5
    while item<end(start):
        yield item
        item=end(item)


def leases():
    # The original Rust selection is already recorded by name. Resolve
    # the corresponding unique installation in the immutable reply loan.
    for row in (c.oracle/'calls.tsv').read_text().splitlines():
        kind,x,y=row.split('\t')
        if kind!='provider': continue
        data=bytes.fromhex(x)
        if y.startswith('03000000'):
            history=list(children(data,0))[5]
            chosen,=[i for i,p in enumerate(children(data,history))
                     if data[p+4]==1 and data[p+5:p+5+len(bytes.fromhex(y[16:]))]==bytes.fromhex(y[16:])]
            y=y[:8]+chosen.to_bytes(4,'little').hex()
        yield f'provider_lease\t{x}\t\t{y}\n'
