"""Each seeded change has a designated test that does not use the other changes."""
import json

def mutations(src,work,run,laser):
    groups=[
        [
            ('drag_scan','live[i]=5','live[i]=1','windows_drag_view'),
            ('lazy_handler','h: first)!=0: value=value|256','h: first)==0: value=value|256','windows_lazy_view'),
            ('card_view','card.card=1','card.card=0','windows_card_view'),
            ('view','actions:,h:,offset: 2','actions:,h:,offset: 1','windows_view'),
            ('page_key','if cr_own(body: key,index: true)','if not cr_own(body: key,index: true)','windows_lazy_key'),
            ('prop','key==112 or key==170','key==112','windows_lazy_node'),
            ('media','if first[card-1]!=0: continue','if first[card-1]==0: continue','windows_guards'),
            ('compact','if patch.remove==1: continue','if patch.remove==0: continue','windows_compact'),
            ('intern','dictionary[id]=next+1','dictionary[id]=next','windows_intern'),
            ('lookup','if key==site: return mid+1','if key==site: return mid','windows_cache'),
            ('page','page=1+((mask>>24)&1)','page=1','windows_companions'),
            ('limits','raw>limit or brotli>compressed','raw>=limit or brotli>compressed','windows_limit_'),
            ('bodies','owners[i]=prior','owners[i]=i+1','windows_bodies'),
            ('decode','ops[used]=pc','ops[used]=0','windows_decode'),
            ('walk','depth: item.depth+1','depth: item.depth','windows_baked_depth'),
            ('literal','code[end]!=40','code[end]==40','windows_literal'),
            ('snapshot','if table[2*i]!=i+1','if table[2*i]==i+1','windows_snapshot'),
            ('cold','return visible+1','return visible','cold'),
            ('margin','if n==2: return 0','if n==1: return 0','windows_m_'),
            ('reach','if retire:', 'if not retire:','windows_r_'),
            ('pitch','var estimate=f64_to_bits(32.0)','var estimate=f64_to_bits(31.0)','windows_pitch'),
            ('rows','const windowLists=new WeakMap();','const windowLists=new Map();','windows_w_27'),
            ('selection','mask=mask|128','mask=mask|64','windows_s_'),
            ('restore','b"Math.abs(node.scrollTop-y)>=1"','b"Math.abs(node.scrollTop-y)>1"','windows_t_'),
            ('lazy','if arm==root: return result','if arm==root: return -1','windows_lazy'),
            ('grouped','s: b"inset-grouped")','s: b"inset")','sheet_inset_grouped_'),
            ('symbol','if sized: return 0','if sized: return 1','windows_symbols'),
            ('schedule','slots[id-1]=0','slots[id-1]=1','windows_schedule'),
            ('drag','if snapshot: return web_windows_height_error','if not snapshot: return web_windows_height_error','windows_height'),
            ('sample','return sample.displacement','return sample.velocity','windows_sample_'),
            ('neutral','if kind==3 and n==2','if kind==2 and n==2','windows_neutral'),
            ('transition','s: b"--exact-height-choice:d"','s: b"--exact-height-choice:f"','windows_height_css'),
        ],
        [('lazy_script','const windowKeyCache=new WeakMap();','const windowKeyCache=new Map();','windows_w_31')]
    ]
    found={}
    for i,seeds in enumerate(groups):
        mutant=src
        for name,needle,bad,_ in seeds:
            assert needle in mutant,name
            mutant=mutant.replace(needle,bad,1)
        path=work/f'mutant{i}.lsrk'
        path.write_text(mutant)
        report=json.loads(run(laser,'test',path,'--native-timeout-ms','3600000','--json','--pilot-fuel','200000000',reject=True))
        complete(report,path)
        assert not report['fuel_exhausted']
        failures=[f['test'] for f in report['failures'] if f['pilot']=='Ok(0)' and
            f['native-o3'].endswith(' 0 0') and f['native-asan-ubsan'].endswith(' 0 0')]
        for name,needle,bad,prefix in seeds:
            test='test_web_'+prefix
            hits=[t for t in failures if t.startswith(test) and
                  (prefix!='windows_height' or test==t)]
            assert hits,(name,failures)
            found[name]={'before':needle,'after':bad,'witness':hits[0]}
    return found

def complete(report,path):
    """A rejected or invalidated test file cannot witness any result."""
    assert report['test_report_version']==2 and not report['entry_errors']
    entry,=report['entries']
    assert entry['path']==str(path) and entry['status']=='complete',entry
    tests=entry['tests']
    assert tests and len(tests)==report['passed']+report['failed']
    assert all(t['status'] in ('passed','failed') for t in tests)
    assert report['passed']==sum(t['status']=='passed' for t in tests)
