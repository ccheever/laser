"""Give every fault a private call path, with the shared original as control."""
from pathlib import Path
import re

specs=[
    (1,'cl_warnings_states','state:b"disabled"','state:b"hover"'),
    (2,'cl_warnings_svg','if id==0: return 0','if id!=0: return 0'),
    (3,'cl_warnings_round_button_label','count>7','count>8'),
    (4,'cl_warnings_empty_state_in_list','card:false','card:true'),
    (5,'cl_warnings_summary_card_in_list','card:true','card:false'),
    (6,'cl_wc_content','var result:u32=2','var result:u32=1'),
    (7,'cl_warnings_keys','cl_wc_supplied(written)','not cl_wc_supplied(written)'),
    (8,'cl_warnings_button','or not cl_wc_is','or cl_wc_is'),
    (9,'cl_warnings_dialog_role','name:b"dialog") or','name:b"box") or'),
    (10,'cl_warnings_level_without_heading','name:b"role")!=0','name:b"role")==0'),
    (11,'cl_wc_sound_path','text.eq_at(0,b"assets/")','text.eq_at(0,b"Assets/")'),
    (12,'cl_warnings_split_light_dark','depth==0','depth!=0'),
    (13,'cl_wc_pair','alpha>0','alpha==0'),
    (14,'cl_wc_white','minimum:f32=3.0','minimum:f32=4.0'),
    (15,'cl_wc_space','c==9','c==11'),
    (16,'cl_warnings_swipe','content==0','content!=0'),
    (17,'cl_warnings_navigation_keys','key!=1 and t[route','key==1 and t[route'),
    (18,'cl_warnings_navigation_split','name:b"navigationSplit",value:b"placeholder"','name:b"navigationSplit",value:b"other"'),
    (19,'cl_warnings_image_source','s[0]<97','s[0]<=97'),
    (20,'cl_wc_match','a[i]!=b[j]','a[i]==b[j]'),
    (21,'cl_wc_many','s[0]!=32','s[0]==32'),
    (22,'cl_wc_style_cmp','if x<y','if x>y'),
    (23,'cl_wc_frame','kind==58 or kind==59','kind==58 or kind==58'),
    (24,'cl_warnings_count_plan','if left==67','if left==66'),
    (25,'cl_wc_frame','t[before+20]==60','t[before+20]==59'),
    (26,'cl_wc_frame','if kind==62: return','if kind==63: return'),
    (27,'cl_warnings_count_plan','p>=stack.at','p>stack.at'),
    (28,'cl_wc_frame','if kind==65: return','if kind==66: return'),
    (29,'cl_wc_candidate','row.inference==2','row.inference==1'),
    (30,'cl_wc_candidate','scope:,id:','scope:scope+1,id:'),
    (31,'cl_wc_count_index','proof=0','proof=1'),
    (32,'cl_wc_count_run','not cl_occ_clear','false and not cl_occ_clear'),
    (33,'cl_warnings_split_light_dark',' or as_u32(b)==as_u32(b>>32)',''),
    (34,'cl_wc_white','blue:f32=0.0722','blue:f32=0.0723'),
    (35,'cl_wc_state','if site==0 and sep!=CS_NONE','if sep!=CS_NONE'),
    (36,'cl_wc_svg_index',' or t.read_u32_le(site+8)!=t.read_u32_le(q+8)',''),
    (37,'cl_warnings_svg','t.read_u32_le(href+12)>0','t.read_u32_le(href+12)>1'),
    (38,'cl_warnings_split_light_dark','first..<end:', 'first..<end-1:'),
    (39,'cl_warnings_split_light_dark',' and depth!=0: depth-=1',': depth=depth-%1'),
    (40,'cl_wc_white','red:f32=0.2126','red:f32=0.2127'),
    (41,'cl_wc_white','green:f32=0.7152','green:f32=0.7153'),
    (42,'cl_wc_white','red:f32=0.2126','red:f32=0.2125'),
    (43,'cl_wc_white','green:f32=0.7152','green:f32=0.7151'),
    (44,'cl_wc_white','blue:f32=0.0722','blue:f32=0.0721'),
    (45,'cl_wc_pattern','      previous_hole=false','      if t.read_u32_le(i+12)!=0: previous_hole=false'),
    (46,'cl_wc_hidden','t[x+20]!=29 and ',''),
    (47,'cl_wc_inside','name:b"section"): section=i','name:b"section") and section==0: section=i'),
    (48,'cl_wc_find_name','if found==0:', 'if true:'),
]
audit_ops={45:11,46:6,47:5,48:16,33:12,34:14,35:1,36:2,37:2,38:12,39:12,40:14,41:14,42:14,43:14,44:14}
def build(source,rows,literal):
    driver=Path(__file__).with_name('replay.lsrk').read_text()
    functions={m[1]:m[0] for m in re.finditer(r'^(?:pub )?fn (cl_\w+)\([^\n]*\n(?:  .*\n)*',source+'\n'+driver,re.M)}
    names=set(functions)
    calls={name:set(re.findall(r'\b(cl_\w+)\(',body))&names-{name} for name,body in functions.items()}
    text=driver
    for op,name,bad,replacement in specs:
        assert functions[name].count(bad)==1,(name,bad)
        changed={name}
        while True:
            more={fn for fn,used in calls.items() if used & changed}
            if more<=changed:break
            changed|=more
        def rename(m):
            return 'cl_fault_'+str(op)+'_'+m[0] if m[0] in changed else m[0]
        assert ('cl_wc_plan_is' if 23<=op<=28 else 'cl_wc_replay') in changed
        for fn in sorted(changed):
            body=functions[fn].removeprefix('pub ')
            if fn==name: body=body.replace(bad,replacement)
            text+='\n'+re.sub(r'\bcl_\w+',rename,body)
        text+=f'\npub fn test_cl_wc_fault_{op}() -> bool:\n  facets no_gc, fuel\n'
        if 23<=op<=28:
            for pair in Path(__file__).with_name('scopes.tsv').read_text().splitlines():
                a,b=pair.split('\t')
                text+=f'  if not cl_fault_{op}_cl_wc_plan_is(t:{literal(a)},want:{literal(b)}): return false\n'
            text+='  return true\n'
            continue
        entry=audit_ops.get(op,21 if op>=29 else op)
        candidates=[r.split('\t')[1:] for r in rows if r.startswith(str(entry)+'\t')]
        needle={46:b'aria-hidden',47:b'SummaryCard',48:b'swipeTrailing'}.get(op)
        if needle:candidates=[r for r in candidates if needle.hex() in r[0]]
        # Only positive diagnostics can witness a dropped warning. Include
        # empty outcomes too, since several mutations cause false positives.
        for a,b in sorted(candidates,key=lambda ab:(not ab[1],len(ab[0])))[:None if op in audit_ops else 80]:
            text+=f'  if not cl_fault_{op}_cl_wc_replay(op:{entry},t:{literal(a)},want:{literal(b)}): return false\n'
        text+='  return true\n'
    return text

def verify(source,rows,literal,work,run,laser):
    text=build(source,rows,literal)
    (work/'faults.lsrk').write_text(source+'\n'+text)
    import test_report
    _,failed=test_report.replay(run,laser,'faults.lsrk',cwd=work,failure=True,logfile=work/'faults.json')
    rejected={int(name.removeprefix('test_cl_wc_fault_')) for name in failed}
    expected={op for op,*_ in specs}
    assert rejected==expected,expected-rejected
    return sorted(rejected)
