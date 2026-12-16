"""Check the FFI return sites from the original paging tests in isolation."""
from pathlib import Path
import sys

def verify(log):
    returns={line.split()[-1] for line in log.splitlines() if line.startswith('PAGES_RETURN ')}
    required=set(Path(__file__).with_name('probe.txt').read_text().split())
    if not required or required-returns:
        raise SystemExit('No successful K return for '+', '.join(sorted(required-returns)))
    feedback={line.split()[-1] for line in log.splitlines() if line.startswith('PAGES_FEEDBACK ')}
    for name in ['gc_paged_map_sorted_reader','gc_paged_map_insert_hinted']:
        if name not in feedback:
            raise SystemExit('No stream feedback for '+name)
    return sorted(returns)

if __name__=='__main__':
    print(len(verify(Path(sys.argv[1]).read_text())), 'distinct K returns from original tests')
