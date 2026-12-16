"""Exercise the real size check at u32::MAX without a 4 GiB allocation."""
import json, os, subprocess

def check(d,s,mutated):
    start=s.index('\n',s.index('if dst.len<64 or base_validate(path)'))
    stop=s.index('\tvar text: Arena[u8]',start)
    # This block follows UTF-8 validation, and precedes all allocation.
    # Specialize the only read, path.len, to a u32 parameter.
    guard=s[start:stop].replace('path.len','length')
    (d/'size.lsrk').write_text('fn allowed(length: u32) -> u32:'+guard+'''
	return 1

fn test_lo_artifacts_framing_bound() -> bool:
	return allowed(4294967270)==1 and allowed(4294967271)==0 and allowed(4294967295)==0
''')
    proc=subprocess.run([os.environ['LASER'],'test','size.lsrk','--json'],cwd=d,capture_output=True,text=True)
    report=json.loads(proc.stdout)
    assert len(report['arms'])==3 and report['entry_errors']==0,report
    assert report['failed']==int(mutated) and report['passed']==int(not mutated),report
    assert bool(proc.returncode)==mutated
