"""Check the materialized saved answers against the pinned plan and decoder."""
from pathlib import Path
import os
import shutil
from stack import driver


def compare(c):
    os.environ['CE_BINDINGS'] = str(c.abi / 'lifecycle.rs')
    shutil.copy('oracle/adapter/image.rs', c.scratch / 'image_adapter.rs')
    shutil.copy('vendor/engine/core-data/oracle/adapter/tables.rs', c.scratch / 'image_tables.rs')
    src = c.scratch / 'saved.rs'
    shutil.copy('engine/oracle/image.rs', src)
    total, valid = map(int, driver(c, src, ['-O', '-L', c.abi, '-lstatic=lifecycle']).split())
    assert total > 1000000 and 0 < valid < total
    return dict(seed='ce1a9e31', cases=total, accepted=valid, refused=total-valid, encoded=valid+21)


def tests():
    from sides import literal
    import struct
    # Independently lay out two wire rows and the expected trimmed loans.
    data = bytearray(b'EXKP\x03\x00\x02\x00')
    spans = []
    def counted(text):
        data.extend(struct.pack('<H', len(text)))
        offset = len(data)
        data.extend(text)
        return offset
    for i, name in enumerate((b'a', b'bc')):
        spans.extend([counted(name), len(name), len(data)])
        data.extend(bytes([i+1])*32)
        for value in (b'  tag  ', b'\tdate ' if i else b''):
            first = counted(value)
            spans.extend([first + len(value) - len(value.lstrip()) if value else 0, len(value.strip())])
        data.extend(struct.pack('<I', 9))
        spans.extend([len(data), 9])
        data.extend(struct.pack('<Bd', 0, 7.5+i))
    assert len(spans) == 18
    code = Path('engine/oracle/image_test.lsrk').read_text()
    expected = literal(struct.pack('<18I', *spans))
    return code.replace('KEPT_WIRE', literal(data)).replace('KEPT_SPANS', expected)


def mutations():
    return [
        ('account capacity', 'if account>65535: return 0', 'if account>=65535: return 0'),
        ('account header', 'size=10+as_u32(account)', 'size=8+as_u32(account)'),
        ('entry counter', 'as_u64(size-2)<<32', 'as_u64(size-1)<<32'),
        ('key extent', 'as_u64(pos)+42+name', 'as_u64(pos)+41+name'),
        ('entry extent', 'if value>CD_KEPT_ENTRY_BYTES:', 'if value>=CD_KEPT_ENTRY_BYTES:'),
        ('full prefix', 'as_u64(pos)>CD_KEPT_IMAGE_BYTES', 'as_u64(pos)>=CD_KEPT_IMAGE_BYTES'),
        ('image extent', 'if end>CD_KEPT_IMAGE_BYTES:', 'if end>=CD_KEPT_IMAGE_BYTES:'),
        ('modified extent', 'or modified>65535:', 'or modified>=65535:'),
        ('wire bound', 'size>CD_KEPT_IMAGE_BYTES', 'size>=CD_KEPT_IMAGE_BYTES'),
        ('entry lower bound', 'size)-8)/38', 'size)-8)/39'),
        ('exact entry loan', 'if n>rows.len/9:', 'if n>=rows.len/9:'),
        ('short entry loan', 'rows.len<room', 'rows.len<=room'),
        ('validator absent', 'if pos==CD_NONE: return 0', 'if pos==CD_NONE: return 1'),
        ('validator trim', 'pos+2+start', 'pos+2'),
        ('validator size', 'as_u32(span)-start', 'as_u32(span)'),
        ('name prefix', 'rows[to]=name+2', 'rows[to]=name'),
        ('value prefix', 'rows[to+7]=value+4', 'rows[to+7]=value'),
        ('secret header', 'return flags|8', 'return flags|4'),
    ]
