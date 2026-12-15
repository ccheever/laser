"""Key, clock, pending break and repeated call replays."""
import json
from pathlib import Path

here=Path(__file__).resolve().parent
codec=['delivery/reader.lsrk','delivery/vendor/game/data/codec.lsrk']


def literals(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'


def key_cases():
    body=[(here/'keys.lsrk').read_text()]
    for i,line in enumerate((here/'keys.txt').read_text().splitlines()):
        channel,ordinal,encoded=map(json.loads,line.split('|'))
        body += [f'pub fn test_gc_frames_key_{i}() -> bool:',
                 f'\treturn gc_frames_check_key(channel: {literals(channel)}, ordinal: {ordinal}, expected: {literals(encoded)})']
    return '\n'.join(body)


def cases():
    body=[key_cases(),(here/'clock.lsrk').read_text(),(here/'turns.lsrk').read_text()]
    headless=[json.loads(line) for line in (here/'headless.txt').read_text().splitlines()]
    assert headless and len(headless)%2==0
    for i in range(0,len(headless),2):
        assert len(headless[i])==8 and len(headless[i+1])==6
        body += [f'pub fn test_gc_frames_break_queue_{i//2}() -> bool:',
                 f'	return gc_frames_test_break_queue({literals(headless[i]+headless[i+1])})']
    turns=list(map(int,(here/'turns.txt').read_text().split()))
    assert len(turns)==1400
    body += ['pub fn test_gc_frames_turns() -> bool:',
             f'	return gc_frames_test_turns({literals(turns)})']
    return '\n'.join(body)+'\n'
