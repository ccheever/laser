import json, re
import subprocess

seeds=[
    ('child index result','LaChildListOutput(ok: v.ok,','LaChildListOutput(ok: true,'),
    ('child index refusal','if not point.ok: return 0','if not point.ok: return 1'),
    ('child spare','if input>=4: failure=7','if input>=3: failure=7'),
    ('child published','if a[list.directory]==2: return 6','if false: return 6'),
    ('lane hex','as_u8(55+digit)','as_u8(56+digit)'),
    ('lane digits','as_u8(48+digit)','as_u8(49+digit)'),
    ('child debug','b"PlacedChild { offset: LayoutPoint { x: LayoutUnit("','b"PlacedChild { x: LayoutUnit("'),
    ('intern M1','v.available.first.tag==0','v.available.first.tag<=1'),
    ('lane M6',' or list.count==0xffffffff',''),
    ('lane M8',' or x.value.span!=y.value.span',''),
    ('intern M12','for i in 0..<37:', 'for i in 0..<36:'),
    ('child release cursor','if saved==0 and length<=as_u64(LA_INLINE_LIST_CAP): return step','if saved==0 and length==0: return step'),
    ('lane readback','a[p+4+i]=row[i]','a[p+4+i]=0'),
    ('lane debug','b" chunks: ["','b" chunks: !"'),
    ('intern growth','a[193]<as_u64(cap)*2','a[193]<=as_u64(cap)*2'),
    ('lane rehash','a[head]=as_u64(p)\n\t\tp=as_u32(a[p+3])','a[head]=0\n\t\tp=as_u32(a[p+3])'),
    ('child event order','a[dir+4+i])\n\t\t\tlet foreign=a[p+1]', 'a[dir+4+hi-1-i])\n\t\t\tlet foreign=a[p+1]'),
    ('child event reservation','if not foreign and ((bind and a[p+1]==0) or (not bind and a[p+1]==1)):', 'if true:'),
    ('lane snapshot offset','if LA_LANE_WORDS>items.count-as_u32(slot):','if false:'),
    ('lane shared truncation','if count%64!=0:', 'if false:'),
    ('size overflow','if length>0xffffffff-LA_INTERN_BASE-8:', 'if length>=0xffffffff-LA_INTERN_BASE-8:'),
    ('break tail bytes','if i<full:', 'if i<=full:'),
    ('child directory','if links!=0 and a[la_child_ring(a:, dir:)]!=0:','if links!=0:'),
    ('hole splitting','if n-size>2:', 'if n-size>=2:'),
    ('recent cache','if a[131+hot]==as_u64(p): a[131+hot]=0','if false: a[131+hot]=0'),
    ('ref overflow','a[p+1]>=limit','a[p+1]>limit'),
    ('lane index range','index>=list.count or item.start_lane>65535','index>=list.count or item.start_lane>65536'),
    ('lane items','count: as_u32(a[p+34])','count: 0'),
    ('child inline','if count==0: return la_child_list_default()', 'if count<=1: return la_child_list_default()'),
    ('child handoff','held: true, retain: false','held: true, retain: true'),
    ('child length','if index>=list.count: return LaChildIterItem','if index>list.count: return LaChildIterItem'),
    ('child no-op','if prior.ok and la_child_equal(x: prior.value, y: item)','if false'),
    ('child replacement','id: old.fragment','id: item.fragment'),
    ('child shift','b: dy)','b: 1)'),
    ('child prefix','if tail>4 or (whole>0 and tail>0):','if tail>=4 or (whole>0 and tail>0):'),
    ('child foreign','if foreign or (i>=first','if false or (i>=first'),
    ('child equality','x.fragment==y.fragment and x.offset.x==y.offset.x and x.offset.y==y.offset.y','true'),
    ('child shared','if a[chunk]!=1: return 6','if false: return 6'),
    ('child pointer','return a[left.directory+4+chunk]==a[right.directory+4+chunk]','return false'),
    ('child tag','tag: 3, id: p','tag: 2, id: p'),
    ('child hold','if a[dir]==0: return la_child_status(2)','if a[dir]==0: return la_child_status(3)'),
    ('child arena','a[dir]!=1 or a[dir+1]!=arena','a[dir]!=1'),
    ('child drop','list.count>4: return la_child_status(5)','list.count>4: return la_child_status(4)'),
    ('child inline release','edit events:, at: 0, tag: 2','edit events:, at: 0, tag: 1'),
    ('child retry','if copy==0:\n\t\t\t\tlet _=la_child_cancel(edit a:, head:)','if copy==0:\n\t\t\t\tlet _=la_child_cancel(edit a:, head: 0)'),
    ('child chunk release','return a[p+1]==0','return false'),
    ('child hash','dst[0]=as_u64(n)','dst[0]=as_u64(n+1)'),
    ('child out of range','if input/32>as_u64(links):','if input/32>as_u64(links)+1:'),
    ('lane index','chunk+1+(index%64)*2\n\tlet item','chunk+1+(index%63)*2\n\tlet item'),
    ('lane truncation','if count>=list.count: return true','if count>0: return true'),
    ('lane detach','if a[old]==1: return old','if a[old]>=1: return old'),
    ('lane bounds','item.span>65535: return false','item.span>65536: return false'),
    ('lane snapshot key','(as_u64(node.generation)<<32)|as_u64(node.index)','as_u64(node.index)'),
    ('lane snapshot lifetime','a[slot+2]=a[slot+2]+1','a[slot+2]=a[slot+2]+2'),
    ('lane checkpoint','item_idx: as_u32(a[p])','item_idx: 0'),
    ('hash flags','(a[35]<<16)','(a[35]<<15)'),
    ('hash rare','if rare:', 'if false:'),
    ('hash mix','0x517cc1b727220a95','0x517cc1b727220a94'),
    ('full key','if a[p+6+i]!=data[i]', 'if false'),
    ('monotone id','a[2]=a[2]+1','a[2]=a[2]+2'),
    ('exhaustion','if a[2]>=0xffffffff','if false'),
    ('retain','a[p+1]=a[p+1]+1','a[p+1]=a[p+1]+2'),
    ('edge handoff','token: prior.value.incoming_break','token: prior.value.exclusions'),
    ('release','if a[p+1]!=0: return 1','if a[p+1]!=0: return 2'),
    ('token byte','if data[i]>255','if data[i]>256'),
    ('exclusion side','side: as_u32(a[p+4])','side: 0'),
    ('capacity','if size>a.len-end','if size>=a.len-end'),
    ('inline calc','deps.calc.first==0','true'),
    ('block percent','deps.percentage.second==0','true'),
    ('fixed inline','not value.fixed_inline.present','value.fixed_inline.present'),
    ('block offer','deps.available_block==0','deps.available_block!=0'),
    ('clearance','deps.clearance==0','true'),
    ('inline proof','or independent','or false'),
]

def focus(source, prefix):
    """Compile the selected tests with their actual transitive K callees."""
    blocks=re.split(r'(?m)(?=^(?:pub )?(?:fn|const|record|sum) )',source.replace('@export_abi\n',''))
    funcs={}
    for b in blocks:
        match=re.match(r'(?:pub )?fn (\w+)\(',b)
        if match:
            funcs[match[1]]=b
    keep={name for name in funcs if name.startswith('test_la_lists_') and re.match(prefix,name[14:])}
    assert keep,prefix
    todo=list(keep)
    while todo:
        b=funcs[todo.pop()]
        for name in re.findall(r'\b(\w+)\(',b):
            if name in funcs and name not in keep:
                keep.add(name)
                todo.append(name)
    removed={b for name,b in funcs.items() if name not in keep}
    return ''.join(b for b in blocks if b not in removed)

def reject(laser,folder,source):
    path=folder/'changed.lsrk'
    rejected={}
    groups={}
    errors=[]
    for name,old,new in seeds:
        prefix='intern'
        if name.startswith('lane '): prefix='lane|snapshot'
        if name.startswith('child '): prefix='child_(0|1|4|5|32|33|65)$|inline_drop|writer|child_retry|child_drain|child_limits|child_order|child_inline_cursor|child_short|child_capacity|child_debug'
        if name.startswith('hash ') or name in ['inline calc','block percent','fixed inline','block offer','clearance','inline proof']:
            prefix='spaces'
        if prefix not in groups:
            groups[prefix]=focus(source,prefix)
            path.write_text(groups[prefix])
            control=subprocess.run([laser,'test',path,'--json','--native-timeout-ms','3600000'],text=True,stdout=subprocess.PIPE,check=True)
            result=json.loads(control.stdout)
            assert result['ok'] and result['passed'] and not result['failed'],result
        original=groups[prefix]
        assert original.count(old)==1,(name,original.count(old))
        path.write_text(original.replace(old,new))
        p=subprocess.run([laser,'test',path,'--json','--native-timeout-ms','3600000'],text=True,stdout=subprocess.PIPE)
        result=json.loads(p.stdout)
        if not p.returncode or not result.get('failed'):
            errors.append((name,result))
            print('miss',name,result)
        else:
            rejected[name]=result['failed']
            print('rejected',name)
    assert not errors,errors
    return rejected
