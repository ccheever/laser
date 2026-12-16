"""Run isolated single-fault copies in one three-arm test build.

Each copy redirects just the path from one ordinary replay to its mutant.
The original test must pass and the same observation on that copy must fail.
A build error, trap or timeout fails the gate.
"""
import json, re, sys
from pathlib import Path

source = Path(sys.argv[1]).read_text()
functions = {m[1]:m[0] for m in re.finditer(
    r'^(?:pub )?fn (\w+)\([^\n]*\n(?:\t[^\n]*\n)+', source, re.M)}
seeds = [
    # Independent audit M2, M4, M5 and M9. Run each in isolation on the
    # Rust-recorded tables, including successful and refused neighbors.
    ('cmap','ct_fmt12 ct_lookup ct_gid ct_ascii ct_compare_map test_ct_cmap','gid>65535 or gid==0','gid>65535'),
    ('tables','ct_value_size ct_sub ct_layout ct_analyze ct_compare_tables test_ct_tables','0..<16:', '0..<15:'),
    ('tables','ct_rules ct_sub ct_layout ct_analyze ct_compare_tables test_ct_tables','i==0 and fmt==2','i==0 and fmt==3'),
    ('cmap','ct_fmt4 ct_lookup ct_gid ct_ascii ct_compare_map test_ct_cmap','high=126','high=127'),
    ('word_cache','ct_emit test_ct_packet_retry','i%5==4','i%5==3'),
    ('certify','ct_face_step test_ct_face_transaction','0x16d6f7278','0x16d6f7279'),
    ('certify','ct_bound_step test_ct_bound_steps','n>flags.len','n>=flags.len'),
    ('session','ct_keep_stack test_ct_stack_filter','65535)!=stack','65535)==stack'),
    ('shaper','ct_visual test_ct_visual_group','hi-lo+1!=p-first','hi-lo+1==p-first'),
    ('utf16','ct_fill test_ct_refusal_and_retry','0xd800+','0xd801+'),
    ('tables','ct_layout ct_analyze ct_compare_tables test_ct_tables','if base==0:', 'if base!=0:'),
    ('certify','ct_proof test_ct_proof_publication','if op==5: no=65536','if op==5: no=65535'),
    ('cmap','ct_lookup ct_gid ct_ascii ct_compare_map test_ct_cmap','else if fmt==12:', 'else if fmt==13:'),
    ('shaper','ct_boundaries test_ct_known_bounds','values[j-1]==x','values[j-1]!=x'),
    ('shaper','ct_ltr test_ct_known_bounds','if flag==0:', 'if flag!=2:'),
    ('word_cache','ct_get ct_compare_cache test_ct_cache','return a[ct_slot(a:, key:, word:)]','return 0'),
    ('fonts','ct_family test_ct_known_bounds','if i==name.len and j==ps.len: break','if i!=name.len and j==ps.len: break'),
    ('word_cache','ct_word_ok test_ct_cache_limits','word.len==0 or word.len>64','word.len==0 and word.len>64'),
    ('word_cache','ct_batch test_ct_cache_limits','text.len>4096','text.len>=4096'),
    ('word_cache','ct_edges test_ct_cache_limits','g[end-8]==g[end-4]','g[end-8]!=g[end-4]'),
    ('typesetter','ct_wrap ct_compare_styles test_ct_styles','if s[1]==2: return 4','if s[1]==2: return 5'),
    # Round 2 in audit order. Run all eleven even on a K-only checkout.
    ('tables','ct_kern ct_analyze ct_compare_tables test_ct_tables','(cov>>8)!=0','(cov>>9)!=0'),
    ('tables','ct_explicit ct_sub ct_layout ct_analyze ct_compare_tables test_ct_tables',' or left>last',''),
    ('tables','ct_layout ct_analyze ct_compare_tables test_ct_tables','(flags&2)','(flags&4)'),
    ('tables','ct_matrix ct_sub ct_layout ct_analyze ct_compare_tables test_ct_tables','for r in 0..<rows','for r in 1..<rows'),
    ('certify','ct_face_finish test_ct_face_identities','cp: 32)\n\t\thy=ct_gid(d: cmap, cp: 45)','cp: 45)\n\t\thy=ct_gid(d: cmap, cp: 32)'),
    ('cmap','ct_fmt12 ct_lookup ct_gid ct_ascii ct_compare_map test_ct_cmap','(glyph+(low-start))&0xffffffff','(glyph+(low-start))'),
    ('tables','ct_class ct_matrix ct_sub ct_layout ct_analyze ct_compare_tables test_ct_tables','target>=n','target>n'),
    ('cmap','ct_fmt4 ct_lookup ct_gid ct_ascii ct_compare_map test_ct_cmap','g>65535','g>65536'),
    ('certify','ct_neighbor test_ct_neighbor_guards','x<=0x482','x<=0x483'),
    ('certify','ct_proof test_ct_hyphen_identity','a[6146]==as_u64(prev) and ',''),
    ('certify','ct_overhang test_ct_overhang_threshold','x< -0.001','x<= -0.001'),
]
result=[]
for i,(file,path,old,new) in enumerate(seeds):
    names=path.split()
    assert old in Path(file+'.lsrk').read_text()
    copy={n:'mut'+str(i)+'_'+n for n in names}
    for name in names:
        body=functions[name].removeprefix('pub ')
        if name==names[0]:
            assert body.count(old)==1,(name,old)
            body=body.replace(old,new)
        print(re.sub(r'\b\w+(?=\()',lambda m:copy.get(m[0],m[0]),body))
    print(f'pub fn test_kill_{i}() -> bool:\n\treturn not {copy[names[-1]]}()')
    result.append(dict(file=file+'.lsrk',function=names[0],was=old,mutant=new,replay=names[-1]))
Path(sys.argv[2]).write_text(json.dumps(result))
