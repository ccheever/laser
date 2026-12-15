def taps(tap):
    def pages(needle,line):
        tap("pages/tests.rs",needle,line)
    def proj(needle,line):
        tap("pages/projection/tests.rs",needle,line)
    pages('assert_eq!(lower.err().as_deref(), Some("link paginated resources"));','println!("CDV reader {}",plan.resource_pages.len());')
    pages('assert_eq!(result.err(), Some(Trap::Malformed { pc: 0 }.asking(site)));',
          'println!("CDV site {:?}",site);')
    pages("assert_eq!(book.page_budget(cap), Some(size.remaining()));",
          'println!("CDV issue {index} {:?} {:?}",issued.call.args,book.page_budget(cap).unwrap());')
    pages('assert_eq!(pending, (index < 9).then_some(index + 1));','println!("CDV reply {index} {} {} {}",page.to_bytes()[2..].iter().enumerate().fold(0u64,|v,(i,b)|v|((*b as u64)<<(8*i))), pending.unwrap_or(u32::MAX as usize),question.appended_page().is_some());')
    pages('assert!(matches!(result, Err(Trap::ValueTooLarge { .. })));','println!("CDV too_large 23");')
    proj('assert!(page_derive(&plan(true), 0).is_none());','''for copy in [true,false] {
        let p=plan(copy);
        let data=crate::cd_projection(&p);
        println!("CDV derive {} {:?}",page_derive(&p,0).map(|v|v.resource).unwrap_or(u32::MAX as usize),data);
        let charges=KeyCharges::default();
        for (k,x) in [(7,20),(2,30),(7,11)] {charges.record(k,x);}
        println!("CDV charges {} {} {}",charges.get(7).unwrap(),charges.get(2).unwrap(),charges.get(0).is_none());
    }''')
    proj("cache.install(first);",'''for (n,prev) in [(1,1),(2,1),(2,0)] {
        let result=match project(&cache,&page(n),prev) {
            Ok(costs)=>costs.length(0) as u64,
            Err(Trap::IterationLimit{..})=>1u64<<32,
            _=>panic!()
        };
        println!("CDV project {n} {prev} {} {result}",cache.costs.as_ref().unwrap().length(0));
    }''')
    for reset in ["false","true"]:
        proj(f"cache.invalidate({reset});",'println!("CDV view {} {}",cache.views[&0].value.get().is_some(),cache.views[&0].previous.borrow().is_some());')

def generate(rows,case):
    import re
    def nums(row):return re.findall(r'\d+',row)
    def literal(ns):return 'b"'+''.join('\\x%02x'%int(n) for n in ns)+'"'
    rounds=['var state=cd_pages(10)','var chunks: Arena[u64]=arena_new(0)']
    checks=[]
    views=[]
    for i,row in enumerate(rows):
        op,*args=row.split()
        if op=='reader':
            case('reader','return cd_page_error(selected: false, gate: 1, key: 6)==1')
        if op=='site':
            gate=args[0]=='Gate'
            case(f'site_{i}',f'return cd_page_error(selected: true, gate: {6 if gate else 1}, key: {6 if gate else 1})=={2 if gate else 3}')
        if op=='too_large':case('too_large','return cd_oversize({})==12'.format(*args))
        if op=='issue':
            idx,*wire,n,b=nums(row)
        if op=='reply':
            j,page,pending,append=args
            assert j==idx
            rounds.append(f'if not cd_page_round(edit state:, edit chunks:, index: {idx}, expected: {literal(wire)}, page: {page}, nodes: {n}, bytes: {b}, pending: {pending}, appended: {append}): return false')
            checks.append(f'if flat.at({j})!={page}: return false')
        if op=='derive':
            import re,json
            result=row.split()[1]
            deriv,code,pages,resources,types,fields=map(json.loads,re.findall(r'\[.*?\]',row))
            body=['var view: FixedArray[u32, 4]=fixed_new()']
            for name,values in [('rows',deriv),('pages',pages),('resources',resources),('types',types),('fields',fields)]:
                body.append(f'var {name}: FixedArray[u32, {len(values)}]=fixed_new()')
                body.extend(f'{name}[{j}]={v}' for j,v in enumerate(values) if v)
            if result!='4294967295':
                body.append(f'if cd_landing(code: {literal(code)}, rows: rows.as_slice().take(0), pool: b"", pages: pages.as_slice(), resources: resources.as_slice(), types: types.as_slice(), fields: fields.as_slice())!=0: return false')
            body.extend([f'let ok=cd_derive(rows: rows.as_slice(), code: {literal(code)}, index: 0, pages: pages.as_slice(), resources: resources.as_slice(), types: types.as_slice(), fields: fields.as_slice(), edit dst: view.as_mut_slice())', 'if ok==0: return CD_NONE=='+result,'if ok!=1: return false','return view[0]=='+result])
            case(f'derive_{i}',"\n\t".join(body))
        if op=='charges':
            case(f'keys_{i}',"return cd_charge_case(a: {}, b: {}, absent: {})".format(*args))
        if op=='project':
            n,prev,prefix,result=args
            case(f'project_{i}',f'return cd_cache_case(previous: {prev}, old: {prefix}, n: {n}, result: {result}) and cd_project(previous: 0, old: 0, count: {prefix}, maximum: 0)=={prefix} and cd_project(previous: {prev}, old: {prefix}, count: {n}, maximum: 0)=={result}')
        if op=='view':
            views.append(f'if not cd_invalidate(edit view:, reset: {str(bool(views)).lower()}): return false')
            views.append('if (view.live!=0)!={} or (view.previous!=0)!={}: return false'.format(*args))
    assert len(checks)==10 and len(views)==4
    init=['var view=CdView(live: 0, previous: 0, reads: 0, items: 0)','var flat: Arena[u64]=arena_new(0)']
    collect=['if not cd_collect_pages(chunks:, edit view:, edit flat:): return false']
    case("appends","\n\t".join(rounds+init+collect+checks+['return cd_page_ask(edit state:, changed: false, open: true, demand: 1)==0']))
    case("view","\n\t".join(['var chunks: Arena[u64]=arena_new(0)','if not chunks.push(f64_to_bits(9.0)): return false']+init+collect+['if flat.at(0)!=f64_to_bits(9.0): return false']+views+['chunks.clear()']+collect+['return flat.len==0 and view.reads==2']))
