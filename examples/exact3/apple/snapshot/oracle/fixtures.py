"""Only the fixture constructors are extracted. Cargo runs the original tests."""
from pathlib import Path

def install(tree,here):
    src=(tree/'apple/src/snapshot_tests.rs').read_text()
    def after(name):
        return src.split('fn '+name+'()',1)[1].split('\n}',1)[0]
    blocks=[]
    for name in ['node_zero_parent_is_distinct_from_no_parent','no_parent_is_outside_the_entire_wire_node_space']:
        case=after(name).split('unsafe {',1)[0]
        blocks.append(case+'sample(&[r], &[0,1,u32::MAX]); }')
    case=after('a_nodes_place_follows_the_applied_scenes_order').split('unsafe {',1)[0]
    blocks.append(case+'sample(&[scene(1,[9,3]),scene(2,[3,9])], &[9,7,8,3,5]); }')
    case=after('scroll_extent_accounts_for_negative_and_rtl_origins')
    build=case.split('let measure =',1)[0]
    for name in ['rtl_rev','rev_y','pos_rev','all_neg']:
        build+='let '+name+' = '+case.split('let '+name+' = ',1)[1].split('let (w, h)',1)[0]+'sample(&['+name+'], &[1,2,3]);\n'
    blocks.append(build+'}')
    case=after('a_kind_or_role_uikit_does_not_present_is_refused_by_name').split('let applied =',1)[0]
    blocks.append(case+'''for r in [revision(Kind::Canvas,None),revision(Kind::Box,Some(Role::Feed)),revision(Kind::Box,Some(Role::Heading))] {
        sample(&[r], &[1]);
    }}''')
    case=after('parent_only_removal_needs_the_scene_consumer_to_cascade')
    first=case.split('held.apply(&',1)[1].split(')\n    .unwrap();',1)[0]
    tail=case.split('let change = ',1)[1].split('let refusal =',1)[0]
    blocks.append(case.split('let mut held =',1)[0]+'let first='+first+'; let change = '+tail+'sample(&[first,change], &[1,2]); }')
    dst=tree/'apple/examples'
    dst.mkdir(exist_ok=True)
    (dst/'snapshot_cases.inc').write_text('fn harvested(){\n'+'\n'.join(blocks)+'\n}\n')
    for name in ('vectors.rs','projection.rs'):
        (dst/('shot_'+name if name=='vectors.rs' else 'projection.inc')).write_bytes((here/name).read_bytes())
