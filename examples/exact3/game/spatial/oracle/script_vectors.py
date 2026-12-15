"""Convert immutable snapshots to row changes between successive hunter calls."""
from pathlib import Path
import struct,sys
root=Path(sys.argv[1])
data=next(root.glob('digest-the*')).read_bytes()
def literal(data):return 'b"'+''.join('\\x%02x'%b for b in data)+'"'
def u32(at):return struct.unpack_from('<I',data,at)[0]
def words(*xs):return struct.pack('<'+'I'*len(xs),*xs)
at=0
requests=edits=0
for tick in range(60):
    assert u32(at)==0xfffffffe
    at+=4
    prior=None
    commands=bytearray()
    expected=bytearray()
    while at<len(data) and u32(at)!=0xfffffffe:
        assert u32(at)==0xffffffff
        n=u32(at+4)
        at+=8
        rows={u32(at+36*i):data[at+36*i:at+36*(i+1)] for i in range(n)}
        at+=36*n
        if prior is None:initial=b''.join(rows.values())
        else:
            for i in prior.keys()-rows.keys():
                commands+=words(7)+prior[i]+bytes(12)
                edits+=1
            for i,row in rows.items():
                if row!=prior.get(i):
                    commands+=words(8)+row+bytes(12)
                    edits+=1
        prior=rows
        survey=bytearray()
        while at<len(data) and u32(at)<7:
            kind=u32(at)
            survey+=data[at:at+52]
            commands+=data[at:at+52]
            at+=52
            size=4+u32(at)*[8,8,12,36,36][kind]
            survey+=data[at:at+size]
            expected+=data[at:at+size]
            at+=size
            requests+=1
    assert len(commands)%52==len(expected)%4==0
    if tick==0 and sys.argv[2]=='survey':
        print(f'pub fn test_space_swarm_survey() -> u32:\n\tfacets no_gc\n\treturn game_space_check_survey(data: {literal(survey)}, words: {literal((root/"script.words").read_bytes()[:16384])})')
    if sys.argv[2]=='ticks':
        print(f'pub fn test_space_tick_{tick}() -> u32:\n\tfacets no_gc\n\treturn game_space_script(rows: {literal(initial)}, requests: {literal(commands)}, expected: {literal(expected)})')
if sys.argv[2]=='hash':
    print(f'''pub fn test_space_digest() -> bool:
	facets no_gc
	return game_space_digest_accepted(value: game_space_digest(words: {literal((root/"script.words").read_bytes())}), axis_box: false)''')
if sys.argv[2]=='counts':print(f'{requests} script requests, {edits} intervening row edits, 60 surveys')
assert at==len(data)
