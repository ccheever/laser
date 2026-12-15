"""Build test-only seeded K variants from the production recovery functions.

Numbers follow the Rust Seed declaration with cfg(test). Keep these negative
controls out of the normal static library. Fail on a stale mutation site.
"""
import os,pathlib,re
s=pathlib.Path(os.environ['S'])
text=(s/'full.lsrk').read_text()
names='sr_record sr_probe sr_log sr_index sr_blocks sr_run sr_slot sr_recover sr_read'.split()
functions=[]
for name in names:
 match=re.search(r'^(?:@export_abi\n)?(?:pub )?fn '+name+r'\(.*?\n(?=\S|\Z)',text,re.M|re.S)
 functions.append(match[0])
k=''.join(functions)
def change(old,new):
 global k
 assert k.count(old)==1,old
 k=k.replace(old,new)
# Gather and replay.
change('if cursor!=at and','if seed!=2 and cursor!=at and')
change('pad=false','pad=seed==3')
change('let boundary=sr_align(pos)','var next=last+%1\n\t\tif seed==10 and last==0: next=0\n\t\tlet boundary=sr_align(pos)')
change('r.num==last+%1','r.num==next')
change('chosen=follows and r.before==prev','chosen=follows and (r.before==prev or seed==5)')
change('r.num!=last+%1 or r.before!=prev','r.num!=next or (seed!=5 and r.before!=prev)')
change('var witness=sr_align(pos)','var witness=sr_align(pos)\n\tif seed==11 and pos>=20480: witness+=4096')
# Checksums, size, filter, delete and replacement controls.
change('if sr32(b: b, p: end)!=sr32(b: b, p: page.info) or not sr_sealed(b: b, p: p, end: end+4):',
       'if seed!=18 and (sr32(b: b, p: end)!=sr32(b: b, p: page.info) or not sr_sealed(b: b, p: p, end: end+4)):')
change('if not sr_sealed(b: b, p: p, end: end+4): return SR_BLOCK','if seed!=1 and not sr_sealed(b: b, p: p, end: end+4): return SR_BLOCK')
change('if block.size>4096:', 'if block.size>4096 or (seed==17 and block.size>256):')
change('if not sr_put(b: b, edit rows: rows, r: r, replace: false):','if (r.size!=SR_NONE or seed!=6) and not sr_put(b: b, edit rows: rows, r: r, replace: seed==7):')
change('if lo!=sr64(b: b, p: block.info) or hi!=sr64(b: b, p: block.info+8):','if seed!=8 and (lo!=sr64(b: b, p: block.info) or hi!=sr64(b: b, p: block.info+8)):')
# Slot header, count and choice. OtherMagic changes the byte before validation.
change('if verdict==SR_FOREIGN','if seed==16 and verdict==SR_UNSUPPORTED+1: return 0\n\tif verdict==SR_FOREIGN')
change('if runs>7:', 'if runs>7 or (seed==14 and runs>6):')
change('let logs=sr32(b: b, p: at)','var offset=at\n\tif seed==13: offset+=4\n\tlet logs=sr32(b: b, p: offset)')
change('if n>184 or not sr_sealed(b: b, p: p, end: p+n)', 'var begin=p\n\tif seed==9 and sr64(b: b,p: p+16)==2 and sr64(b: b,p: p+24)==1: begin+=16\n\tif n>184 or not sr_sealed(b: b, p: begin, end: p+n)')
change('if h>g:', 'if (h>g)!=(seed==4):')
change('let logs=sr32(b: b, p: logbase)','var count_at=logbase\n\tif seed==13: count_at+=4\n\tlet logs=sr32(b: b, p: count_at)')
change('let status=sr_run(', 'if seed==15 and i>=4: continue\n\t\tlet status=sr_run(')
change('let status=sr_recover(','''if seed==12:
		for j in 0..<files.len:
			let f=files.at(j)
			if f.id<2 and (f.size>184 or not sr_zero(b: b,p: f.base,end: f.base+f.size)):
				let v=b.at(f.base)
				b[f.base]=as_u8(as_u32(v)^32)
	let status=sr_recover(''')
for name in names:
 k=k.replace(name+'(',name+'_seeded(seed: seed, ').replace('fn '+name+'_seeded(seed: seed,','fn '+name+'_seeded(seed: u32,')
change('let status=sr_log_seeded(seed: seed,','var logseed=seed\n\t\tif seed==10 and (state.epoch!=1 or sr64(b: b,p: p+16)!=2): logseed=0\n\t\tlet status=sr_log_seeded(seed: logseed,')
(s/'seeded.lsrk').write_text(text+'\n'+k)
def body(name):
 return re.search(r'^fn '+name+r'\(.*?\n(?=\S|\Z)',text,re.M|re.S)[0]
unchecked=body('sr_apart').replace('sr_apart(', 'sr_without_overlap(').replace('if a.id==d.id and','if false and')
walk=body('sr_walk').replace('fn sr_walk(', 'fn sr_test_walk(any: bool, ').replace('let found=sr_group(', 'var allowed=s\n\t\tif any: allowed.fresh=true\n\t\tlet found=sr_group(').replace('place: s, edit frames:','place: allowed, edit frames:')
unpack=body('sr_unpack').replace('fn sr_unpack(', 'fn sr_test_unpack(any: bool, ').replace('return sr_walk(', 'return sr_test_walk(any: any, ')
with (s/'seeded.lsrk').open('a') as out:
 out.write(unchecked+walk+unpack+pathlib.Path('oracle/private.lsrk').read_text())
