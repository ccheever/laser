"""Require a runtime test failure for each single source mutation."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import os
import re
import subprocess

edits = [
    ('readtext', 'n=gd_blob(edit r:, src:, text: true)', 'n=gd_blob(edit r:, src:, text: false)'),
    ('readprogress', 'if arg==as_u64(pos):', 'if arg!=as_u64(pos):'),
    ('readspan', 'op: op-11, size: arg', 'op: op-11, size: 0'),
    ('readcap', 'if as_u64(n)>arg:', 'if as_u64(n)>=arg:'),
    ('readscalar', 'return gd_inspect(src:, kind: op, pos:)', 'return gd_inspect(src:, kind: 1, pos:)'),
    ('depth', 'parent:, depth: 0)', 'parent:, depth: p/8)'),
    ('record', 'if container==15 or container==17:', 'if container!=15 or container==17:'),
    ('project', 'payload: c.payload.first,', 'payload: 0,'),
    ('named', 'id: gd_fnv1a(name)', 'id: 0'),
    ('badname', 'if not gd_utf8(name):', 'if false:'),
    ('previous', 'word: previous, rounds:', 'word: 0, rounds:'),
    ('kind', 'kind: 1, data: tail.take', 'kind: 2, data: tail.take'),
    ('tag', 'kind: 2, data: tail.take', 'kind: 1, data: tail.take'),
    ('text', 'if not gd_utf8(topic):', 'if false:'),
    ('lastbyte', 'end>4294967291', 'end>=4294967291'),
    ('rowlimit', 'next==GC_DELIVERY_NONE or size', 'next==0 and false or size'),
    ('slotlimit', 'or size==GC_DELIVERY_NONE:', 'or false:'),
    ('request', 's.bytes=gc_delivery_room(have: bytes, need: as_u32(end))', 's.bytes=0'),
    ('growth', 'if have>=2147483648: return need', 'if have>=2147483648: return have'),
    ('rowroom', 'next>=rows', 'next>rows'),
    ('slotroom', 'size>slots:', 'size>slots+1:'),
    ('step', 's.steps+=as_u64(size)', 's.steps+=0'),
    ('mix', '0xff51afd7ed558ccd', '0xff51afd7ed558ccf'),
    ('source', 'if a.kind!=b.kind or a.has_source!=b.has_source', 'if a.kind!=b.kind'),
    ('generation', 'and a.source.generation==b.source.generation', 'and true'),
    ('scan', 's.steps=as_u64(s.cues)', 's.steps=0'),
    ('search', 'if not search and stream.read_u64_le', 'if stream.read_u64_le'),
    ('last', 'rows[n-1])<tick', 'rows[n-1])<=tick'),
    ('load', 'while held>=(size>>1)', 'while held>(size>>1)'),
    ('tablelimit', 'if size>=1073741824:', 'if size>=268435456:'),
    ('n', 'return last.n+1', 'return last.n'),
    ('saturation', 'return last.n\n', 'return 0\n'),
    ('release', 'if not debug: s.steps=0', 'if not debug: s.steps=1'),
    ('cache', 's.size=0\n\ts.tick=0', 's.size=state.size\n\ts.tick=0'),
    ('cold', 'if cut.cues!=0: return', 'if cut.messages!=0: return'),
    ('confirmed', 'read_u64_le(at)>=confirmed', 'read_u64_le(at)>confirmed'),
    ('retained', 'stream[i-bytes]=stream[i]', 'stream[i-bytes]=0'),
    ('discard', 's.messages-=cut.messages', 's.messages-=0'),
    ('retry', 's.rows=cut.cue_bytes+4', 's.rows=cut.cue_bytes+3'),
    ('take', 'bits: as_u64(cut.cues)', 'bits: 0'),
    ('cursor', 'GcDelivery(lifetime:, through: 0)', 'GcDelivery(lifetime:, through: 1)'),
    ('eq', 'if a[i]!=b[i]: return false', 'if false: return false'),
    ('eqdigest', 'a.digest!=b.digest or ', ''),
    ('saved', 'at: 4, src: stream.take(end)', 'at: 3, src: stream.take(end)'),
    ('savefull', 'end>dst.len-4', 'end>=dst.len-4'),
    ('payload', 'gd_end(edit r:, limit: payload.len)', 'r.code==0'),
    ('sequencecap', 'n=gd_seq_length(edit r:, src:, cap:)', 'n=gd_length(edit r:, src:, count: true)'),
    ('stringcap', 'if length>cap:', 'if length>=cap:'),
    ('zerowidth', 'if nodes[p+13]==0: n=0', 'if nodes[p+13]==0: return gd_error(edit r:, code: 2, at: 0, why: 9)'),
    ('caporder', 'nodes[at+7]=cap', 'nodes[at+7]=0'),
    ('captail', 'if not gd_end(edit r: c, limit: caps.len): return c', 'if c.code!=0: return c'),
    ('bits', 'r.ty=bits', 'r.ty=0'),
    ('open', 's.digest=digest', 's.digest=0'),
    ('badopen', 'messages.code!=0 or cues.code!=0', 'false'),
    ('src', 'if present==1:', 'if present==0:'),
    ('badtext', 'let _=gd_blob(edit r:, src:, text: true)', 'let _=gd_blob(edit r:, src:, text: false)'),
    ('stringtext', 'let length=gd_blob(edit r:, src:, text: true)', 'let length=gd_blob(edit r:, src:, text: false)'),
    ('order', 'prior==tick and before<item', 'prior==tick and before>item'),
    ('through', 'if tick<through: continue', 'if tick<=through: continue'),
    ('staged', 'GcPolicy.Staged: plan.retain=1', 'GcPolicy.Staged: tag=1'),
    ('replay', 'GcPolicy.Replay: tag=2', 'GcPolicy.Replay: tag=1'),
    ('full', 'plan.full=1', 'plan.full=0'),
    ('unsorted', 'if prior<tick or', 'if prior>tick or'),
]
source = Path('delivery.lsrk').read_text()
# Keep one random batch and all three deterministic state histories.
tests = Path('replay.lsrk').read_text().split(source, 1)[1]
tests = re.sub(r'pub fn test_gc_delivery_seed_[1-5]\(\) -> bool:\n[^\n]+\n', '', tests)
g = Path(__file__).resolve().parents[2]
prelude = ''.join((g / p).read_text() for p in (g / 'base/join').read_text().splitlines())
code = source[source.index('record GcDeliveryName:'):]
for name, old, new in edits:
    assert code.count(old) == 1, (name, old, code.count(old))


def run(edit):
    name, old, new = edit
    path = Path('mutate_' + name + '.lsrk')
    path.write_text(prelude + source[:source.index('record GcDeliveryName:')] +
                    code.replace(old, new) + tests)
    result = subprocess.run([os.environ['LASER'], 'test', str(path), '--target=native64'],
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    path.with_suffix('.log').write_text(result.stdout)
    if result.returncode and 'FAIL test_gc_delivery_' in result.stdout:
        path.unlink()
        return True
    print(name, result.stdout[:500], flush=True)
    return False


with ThreadPoolExecutor(max_workers=2) as pool:
    failures = [e[0] for e, ok in zip(edits, pool.map(run, edits)) if not ok]
if failures:
    raise SystemExit(f'Surviving or invalid mutations {failures}')
print(f'rejected {len(edits)} mutations')
