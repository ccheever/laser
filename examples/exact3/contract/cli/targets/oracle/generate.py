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
    if stem=='tags': lines.extend(package_loan_vectors())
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


def common():
    wire=(c.oracle/'adapter/transport.rs').read_text()
    return '\n'.join([
        'mod preflight { pub mod transport { use serde_json::Value;',
        section(wire,'pub(crate) struct Wire','    fn strings<'), '}}}',
        section((c.oracle/'admission.rs').read_text(),'fn hex(', 'fn main()')
    ])


def tags():
    src=(c.cli/'src/sources/preflight.rs').read_text()
    methods='\n'.join(section(src,'    fn '+name+'(','\n    }')+'\n    }' for name in ('check_local_tags','complete'))
    return common()+(c.oracle/'tags.rs').read_text().replace('METHODS',methods)


def package_loan_vectors():
    def frame(tag,data):
        return (len(data)+1).to_bytes(4,'little')+bytes([tag])+data

    for line in (c.oracle/'calls.tsv').read_text().splitlines():
        kind,x,y=line.split('\t')
        if kind!='operations' or y=='-': continue
        data=bytes.fromhex(x)
        names=[]
        def string(p):
            length=int.from_bytes(data[p:p+4],'little')
            return data[p+5:p+4+length]
        for row in children(data,list(children(data,0))[1]):
            _,origin,modules,calls,views=children(data,row)
            if data[origin+4]==1: names.append(string(origin))
            for op in children(data,modules):
                names.append(string(list(children(data,op))[1]))
            for table in (calls,views):
                for pair in children(data,table):
                    names.append(string(next(children(data,pair))))
        packet=frame(8,data[5:]+frame(6,b''.join(frame(1,v) for v in names)))
        answer=bytes.fromhex(y)
        out=bytearray()
        at=0
        def number():
            nonlocal at
            at+=4
            return int.from_bytes(answer[at-4:at],'little')
        def loan():
            nonlocal at
            length=number()
            out.extend(names.index(answer[at:at+length]).to_bytes(4,'little'))
            at+=length
        while at<len(answer):
            out.extend(number().to_bytes(4,'little'))
            loan()
            count=number()
            out.extend(count.to_bytes(4,'little'))
            for _ in range(count): loan()
        yield f'package_loans\t{packet.hex()}\t\t{out.hex()}\n'


def metadata():
    src=(c.cli/'src/preflight.rs').read_text()
    return '\n'.join([common(),(c.oracle/'metadata.rs').read_text(),
        section(src,'#[derive(Clone, Deserialize)]','pub(crate) fn declaration_issues('),
        section(src,'#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]','/// Check the app'),
        section(src,'pub(crate) fn declaration_issues(', '#[derive(Clone)]\npub(crate) struct PackageUse'),
        section(src,'pub(crate) struct Issues', "    pub(crate) fn unknown<'b>"), '}',
        function(src,'segment'),function(src,'nonempty'),
        function((c.cli/'src/sources/preflight.rs').read_text(),'has_manifest_refusal')])
