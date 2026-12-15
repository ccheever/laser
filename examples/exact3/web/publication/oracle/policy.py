import os,re
from pathlib import Path

region='development fragment embed snapshot selected surface routed admitted eligible can_defer sdui tx_eligible edit_only share_data data_admitted share_url stack'
cover='shell not_found shared query_params queried routed request baked'
fallback='literal failed regions refused'

def bind(fields):
    return ''.join(f'let {name}=flags&{1<<i}!=0;\n' for i,name in enumerate(fields.split()))

def pack(names):
    return ' | '.join(f'(({n} as u32)<<{i})' for i,n in enumerate(names.split()))

def extract(work,run):
    src=(Path(os.environ['RUST_TREE'])/'web/src/lib.rs').read_text()
    partial=src[src.index('let full_documents'):src.index('    #[cfg(test)]\n    if census.publication_work.share_by_shells')]
    partial+=src[src.index('let baked_stack'):src.index('let mut control_needs = BTreeMap')]
    partial=re.sub(r'region_tx::check_eligible\(.*?\) && !uses_sdui','tx_eligible && !uses_sdui',partial,flags=re.S)
    partial=re.sub(r'let release_single_session = .*?;', '',partial)
    for call,name in [('options.fragment.is_none()', '!fragment'),('census.embed.is_none()','!embed'),
        ('snapshot.is_none()','!snapshot'),('routes::split::selected(&plan)','selected'),
        ('drawing::Drawings::any_surface(&plan)','surface'),('regions::literal::admitted(&plan, &routes, census, &all_tabs)','admitted'),
        ('regions::eligible(&plan)','eligible'),('regions::can_defer(&plan)','can_defer'),
        ('sdui::publish::plan_uses_sdui(&plan)','sdui'),('drawing::Drawings::can_share_data(&plan)','share_data'),
        ('regions::data_split::admitted(&plan, &routes, map)','data_admitted'),
        ('regions::share_url(shells.len(), routes.len(), plan.routes.len())','share_url'),
        ('!regions::stack_views(&plan).is_empty()','stack'),('options.development','development'),
        ('census.edit_only','edit_only'),('census.tx_split = tx_split;', '')]:
        assert call in partial,call
        partial=partial.replace(call,name)
    partial=partial.replace('census.route_launch =','let route_launch =')
    partial=re.sub(r'census\.(\w+) = ',r'let \1 = ',partial).replace('census.','')
    code='fn regions(cold:usize,flags:u32)->u32 {\n'+bind(region)
    code+='let cold_entries=[ColdEntries::Automatic,ColdEntries::Full,ColdEntries::CompareDeferred][cold];\n'
    code+=partial+pack('literal_regions request_regions split_regions uses_sdui tx_split data_regions shared_region_url baked_stack route_launch')+'\n}\n'
    part=src[src.index('let pattern_shell ='):src.index('census.ink_order =')]
    for call,name in [('shells.contains(file)','shell'),('file == "404.html"','not_found'),
        ('census.shared_region_url','shared'),('!plan.query_params.is_empty()','query_params'),
        ("url.contains('?')",'queried'),('request_regions','request'),('baked_stack','baked')]:
        assert call in part,call
        part=part.replace(call,name)
    code+='fn cover(flags:u32)->u32 {\n'+bind(cover)+re.sub(r'census\.(\w+) = ',r'let \1 = ',part).replace('census.','')
    code+=pack('defer_route_links pattern_cover defer_cover')+'\n}\n'
    part=src[src.index('if census.literal_regions'):src.index('        // The deferred draft')]
    code+='fn fallback(flags:u32)->u32 {\n'+bind(fallback)
    code+=part.replace('census.literal_regions','literal').replace('result.is_err()','failed').replace('census.regions.is_none()','!regions').replace('!census.refusals.is_empty()','refused')
    code+='if refused {1} else if failed {2} else {3} } else {0} }\n'
    out=work/'policy.rs'
    out.write_text(code)
    os.environ['PRIVATE_POLICY']=str(out)
    run('rustc','--edition=2021','oracle/policy.rs','-o',work/'policy')
    return run(work/'policy')

def tests(stage):
    rows=Path('oracle/policy.tsv').read_text().splitlines()
    stage['policy_vectors']=len(rows)
    checks=[]
    for row in rows:
        op,*nums=row.split()
        flags,expected=map(int,nums[-2:])
        name,names={'r':('regions',region),'c':('cover',cover),'f':('fallback',fallback)}[op]
        args=', '.join(f'{n}: {str(bool(flags&(1<<i))).lower()}' for i,n in enumerate(names.split()))
        if op=='r': args='cold: '+nums[0]+', '+args
        checks.append(f'\tif web_publication_{name}({args})!={expected}: return false\n')
    return ''.join(f'\npub fn test_web_publication_policy_{i}() -> bool:\n'+''.join(checks[i:i+16])+'\treturn true\n'
                   for i in range(0,len(rows),16))
