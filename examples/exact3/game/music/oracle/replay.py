from pathlib import Path
import struct,sys
root=Path(sys.argv[1])
def literal(name):
    return 'b"'+''.join('\\x%02x'%b for b in (root/name).read_bytes())+'"'
print('''fn game_music_read_samples(bytes: Slice[u8], edit dst: Slice[f32]) -> unit:
	facets no_gc
	for i in 0..<dst.len:
		dst[i]=f32_from_bits(bytes.read_u32_le(4*i))

fn game_music_same(samples: Slice[f32], bytes: Slice[u8]) -> bool:
	facets no_gc
	if bytes.len!=samples.len*4: return false
	for i in 0..<samples.len:
		let a=f32_to_bits(samples[i])
		let b=bytes.read_u32_le(i*4)
		if a!=b and not ((a&0x7fffffff)>0x7f800000 and (b&0x7fffffff)>0x7f800000): return false
	return true
''')
for name in ('a','b','bounded','stereo','mono','gaps'):
    blob=(root/(name+'.exm1')).read_bytes()
    ch,rate,n,start,end,bar=struct.unpack_from('<H2xIQQQI',blob,4)
    print(f'''pub fn test_music_vector_{name}() -> bool:
	facets no_gc
	var raw: FixedArray[f32, {n*ch}]=fixed_new()
	var bytes: FixedArray[u8, {len(blob)}]=fixed_new()
	let data: Slice[u8]={literal(name+'.raw')}
	let expected: Slice[u8]={literal(name+'.exm1')}
	let read=game_music_read_samples(bytes: data, edit dst: raw.as_mut_slice())
	let h=game_music_track(src: raw.as_slice(), edit dst: bytes.as_mut_slice(), channels: {ch}, rate: {rate}, bar: {bar}, start: {start}, end: {end})
	if h.error!=0 or h.total!={n} or h.blocks!={(n+1023)//1024}: return false
	for i in 0..<{len(blob)}:
		if bytes[i]!=expected[i]: return false
	return true
''')
print(f'''pub fn test_music_audio_player_mix() -> bool:
	facets no_gc
	var sfx: FixedArray[f32, 3200]=fixed_new()
	var music: FixedArray[f32, 3200]=fixed_new()
	var dst: FixedArray[f32, 3200]=fixed_new()
	let a=game_music_read_samples(bytes: {literal('sfx')}, edit dst: sfx.as_mut_slice())
	let b=game_music_read_samples(bytes: {literal('bus')}, edit dst: music.as_mut_slice())
	let clips=game_music_mix(sfx: sfx.as_slice(), music: music.as_slice(), edit dst: dst.as_mut_slice(), bus: 1.0, master: 1.0)
	return clips=={(root/'clips').read_text()} and game_music_same(samples: dst.as_slice(), bytes: {literal('combined')})

pub fn test_music_clock_vectors() -> bool:
	facets no_gc
	let data: Slice[u8]={literal('intervals')}
	for i in 0..<1024:
		let j=i*20
		let frames=game_music_tick(tick: data.read_u64_le(j), rate: data.read_u32_le(j+8), hz: data.read_u32_le(j+12))
		if frames!=data.read_u32_le(j+16): return false
	return true
''')
# The first checkpoint already included these cases. Bind them to the
# captured PCM and progress as well as the handwritten private invariants.
tests=Path('music_tests.lsrk').read_text()
tests=tests.replace('return s.count==1 and s.fired==3',f'return s.count==1 and s.fired==3 and game_music_same(samples: audio.as_slice(), bytes: {literal("scheduler")})')
tests=tests.replace('return r.cursor==868',f'if not game_music_same(samples: pcm.as_slice().take(2048), bytes: {literal("decoded")}): return false\n\tif not game_music_same(samples: dst.as_slice(), bytes: {literal("loop")}): return false\n\treturn r.cursor==868')
checks=[]
for name,first in [('q',2),('q_wrap',0),('q2',1),('q3',3)]:
    cursor,gen,missed,used,credit,nxt=(root/(name+'.state')).read_text().split()
    checks.append(f'''	if first=={first}:
		if not game_music_same(samples: dst.as_slice(), bytes: {literal(name)}): return false
		if q.cursor!={cursor} or q.generation!={gen} or q.missed!={missed} or q.used!={used} or 8-q.used!={credit}: return false
		if game_music_next(q:, tags: tags.as_slice(), start: h.start, end: h.end)!={nxt}: return false''')
print(tests.replace('\tif q.missed!=missed','\n'.join(checks)+'\n\tif q.missed!=missed'))
