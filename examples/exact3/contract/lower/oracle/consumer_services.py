"""Reproduce the session role bytes and select the difftest tag lookup closure."""
import ast
from pathlib import Path
import shutil
import struct
import sys

from cli import reachable
from join import joined, library


def role_bytes(src):
    # The pinned kernel schema uses offsets into a single byte ROM.
    # See vendor/kernel/style/vendor/kernel/schema/build/rows.lsrk.
    rom=src/'vendor/kernel/style/vendor/kernel/schema/rom.lsrk'
    data=ast.literal_eval(rom.read_text().splitlines()[0].split('=',1)[1].strip())
    def word(at):
        return struct.unpack_from('<I',data,at)[0]
    def children(at):
        assert data[at] in (ord('['),ord('{'))
        return [word(word(at+5)+4*i) for i in range(word(at+1))]
    def string(at):
        assert data[at]==ord('"')
        return data[at+5:at+5+word(at+1)]
    fields=children(1)
    groups={string(k):v for k,v in zip(fields[::2],fields[1::2])}
    names=[string(children(row)[0]) for row in children(groups[b'colors'])]
    assert len(set(names))==len(names)==44
    return b''.join(struct.pack('<BI',65<=name[0]<=90,len(name))+name for name in names)


def stage_consumers(src,work):
    roles=src/'shared/forma_roles.lsrk'
    line=next(line for line in roles.read_text().splitlines() if line.startswith('const CL_FORMA_ROLE_BYTES:'))
    if ast.literal_eval(line.split('=',1)[1].strip())!=role_bytes(src):
        raise ValueError('Forma role bytes differ from the pinned kernel schema')
    tags=src/'tags'
    body=library(syntax=True)+'\n'+'\n'.join(joined(tags/p).expandtabs(2) for p in ('tables.lsrk','lookup.lsrk'))
    roots=['cl_tags_attr','cl_tags_kind','cl_tags_style','cl_tags_tag','cl_tags_entry']
    ops=reachable(body,roots).replace('@export_abi\n','')
    ops=ops.replace('\nfn cl_tags_kind(', '\npub fn cl_tags_kind(')
    (work/'edit_ops.lsrk').write_text(ops)


if __name__=='__main__':
    src=Path(__file__).resolve().parents[1]
    work=Path(sys.argv[1])
    work.mkdir(parents=True,exist_ok=True)
    stage_consumers(src,work)
    for path in (src/'types.lsrk',src/'shared/forma_roles.lsrk',src/'shared/edit_tags.lsrk'):
        shutil.copyfile(path,work/path.name)
