"""One local change per scheduler rule. A rejected build alone gets no credit."""
from pathlib import Path
import tempfile
import shutil

edits = {
    'quiet': ('job.quiet!=0', 'job.quiet==0'),
    'checkout': ('needle: b"checkout"', 'needle: b"checkOut"'),
    'visit_amplifier': ('jobs.len/9)*100', 'jobs.len/9)*99'),
    'defaults': ('dst[4]=2', 'dst[4]=1'),
    'target_name': ('b"early-target"', 'b"early-targeT"'),
    'slot_count': ('return slots', 'return 1'),
    'browser_limit': ('dst[0]=browser', 'dst[0]=early'),
    'target_limit': ('dst[0]=early', 'dst[0]=simulator'),
    'reservation': ('dst[0]=job.simulator_slots', 'dst[0]=job.simulator'),
    'active_reader': ('readers: other.reads', 'readers: job.reads'),
    'active_writer': ('writers: other.exclusive', 'writers: job.exclusive'),
    'exclusive': ('if not pooled: return 0', 'if not pooled: return 1'),
    'overflow': ('total<used', 'total>used'),
    'pool_boundary': ('used>limit[0]', 'used>=limit[0]'),
    'negative_order': ('return ~bits', 'return bits'),
    'publisher_first': ('left.publishes>right.publishes', 'left.publishes<right.publishes'),
    'tie': ('return a<b', 'return a>b'),
    'credit': ('available<cost', 'available<=cost'),
    'cancellation': ('progress[2]=1', 'progress[2]=0'),
    'winner': ('return best', 'return LO_SCHEDULE_NONE'),
    'last_publisher': ('let index=count-1-i', 'let index=i'),
    'publisher_name': ('text.eq_at(as_u32(start), needle)', 'true'),
    'missing_publisher': ('0x100000000|as_u64(n)', '0x200000000|as_u64(n)'),
    'short_output': ('0x200000000|as_u64(n)', '0x100000000|as_u64(n)'),
    'edge_order': ('dst[n]=index', 'dst[n]=i'),
}


def check(run, laser, source, vectors):
    rejected = []
    with tempfile.TemporaryDirectory() as temp:
        path = Path(temp)
        shutil.copy('types.lsrk', path)
        for label, (before, after) in edits.items():
            print("Mutation", label, flush=True)
            assert source.count(before) == 1, label
            (path / 'admission.lsrk').write_text(source.replace(before, after))
            run([laser, 'build', 'admission.lsrk', '--lean', '--dev', '--target=wasm32',
                 '-o', 'fault.wasm'], cwd=path)
            message = run(['node', 'oracle/wasm.js', path / 'fault.wasm', vectors], reject=True)
            assert 'AssertionError' in message, (label, message[-500:])
            rejected.append(label)
    return rejected
