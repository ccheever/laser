"""Each change must build and produce an observable disagreement on Wasm."""
import subprocess
from concurrent.futures import ThreadPoolExecutor
from run import build

# Replace one expression in the named function. A stale seed is an error.
SEEDS=[
    ("la_leaf_sizing_is_replaced","==LA_LEAF_SIZING_REPLACED","!=LA_LEAF_SIZING_REPLACED"),
    ("la_leaf_components","return ratio==","return ratio!="),
    ("la_leaf_transfer_natural","px/ratio","px*ratio"),
    ("la_leaf_transfer_natural","px*ratio","px/ratio"),
    ("la_leaf_metrics_measure_leaf_measure","if not la_leaf_metrics_valid","if false and not la_leaf_metrics_valid"),
    ("la_leaf_metrics_measure_leaf_measure","answer.inline_sizes=","answer.block_sizes="),
    ("la_leaf_metrics_measure_leaf_measure","answer.block_sizes=","answer.inline_sizes="),
    ("la_measure_leaf_measure","if not source.posted","if false"),
    ("la_measure_leaf_measure","if not reply.ok","if false"),
    ("la_measure_leaf_measure","if not la_leaf_metrics_valid","if false and not la_leaf_metrics_valid"),
    ("la_simple_tree_has_source","and same","and true"),
    ("la_leaf_post","different and stale","false"),
    ("la_leaf_post","changed and previous!=next","changed"),
    ("la_leaf_post","old_hint!=new_hint","false"),
    ("la_leaf_table_edit","links[slot+3]=undo[depth-1]","links[slot+3]=LA_PAGE_SOME"),
    ("la_leaf_table_edit","if op==LA_LEAF_AWAIT:","if false:"),
    ("la_leaf_table_edit","if depth>=capacity","if depth>capacity"),
    ("la_leaf_table_edit","links[1]=as_u64(slot+1)","links[1]=0"),
    ("la_leaf_table_edit","op==LA_LEAF_RESTORE and depth==0","false"),
    ("la_leaf_table_edit","if as_u64(capacity)>keep","if as_u64(capacity)>=keep"),
    ("la_leaf_table_edit","result[0]=LA_PAGE_SOME|links[2]","result[0]=0"),
    ("la_leaf_table_edit","LA_LEAF_MORE_LINKS|as_u64(slot+4)","LA_LEAF_MORE_LINKS|as_u64(slot+5)"),
    ("la_leaf_memo_lookup","not direct and baseline>height","false"),
    ("la_leaf_baseline_safe","baseline<cap","baseline<=cap"),
    ("la_leaf_baseline_safe","height.raw==cap","false"),
    ("la_leaf_memo_lookup","epoch!=v.epoch","false"),
    ("la_leaf_memo_lookup","env!=v.env","false"),
    ("la_leaf_memo_lookup","w.raw<v.max_w","w.raw<=v.max_w"),
    ("la_leaf_memo_lookup","not reuse or not h.present","not h.present"),
    ("la_leaf_memo_record","v.last_w=known.first.raw","v.last_w=0"),
    ("la_leaf_memo_record","cap!=LA_NO_LEAF_UNIT","false"),
    ("la_leaf_cacheable","not m.has_ratio","true"),
    ("la_leaf_cacheable","and m.has_natural_size","and true"),
    ("la_leaf_cacheable","min_content==m.block_sizes.max_content","min_content<=m.block_sizes.max_content"),
    ("la_measure_leaf_cached","if not known.first.present and m.size.first","if false and m.size.first"),
    ("la_leaf_apply_block_offer","parent.id!=LA_DISPLAY_BLOCK","true"),
    ("la_leaf_apply_block_offer","float_side!=LA_FLOAT_SIDE_NONE","false"),
    ("la_leaf_apply_block_offer","if not length.ok","if false"),
    ("la_leaf_resolve","return la_leaf_content(v: v.resolved.value.raw, edge:)","return fallback"),
    ("la_leaf_bounds","lower=0","lower=10"),
    ("la_leaf_plan","and insets","and not insets"),
    ("la_leaf_plan","not f.x.ignore_size","true"),
    ("la_leaf_plan","not f.x.ignore_bounds","true"),
    ("la_leaf_transfer","block!=vertical","block==vertical"),
    ("la_leaf_transfer","if plan.border_ratio: return","if false: return"),
    ("la_leaf_keywords","if not block: return bounds","if block: return bounds"),
    ("la_leaf_keyword","return la_leaf_some(sizes.min_content)","return la_leaf_some(sizes.max_content)"),
    ("la_leaf_keyword","return la_leaf_some(sizes.max_content)","return la_leaf_some(sizes.min_content)"),
    ("la_leaf_size_for","if not x.known.present and y.known.present","if false"),
    ("la_leaf_answer_inline","f.children or f.text","f.text"),
    ("la_leaf_answer_inline","f.children or f.text","f.children"),
    ("la_leaf_answer_inline","and f.unsupported","and false"),
    ("la_leaf_answer_inline","if not ratio.ok","if false"),
    ("la_leaf_length_error","if not f.x.size.resolved.ok","if false"),
    ("la_leaf_length_error","if not f.y.size.resolved.ok","if false"),
    ("la_leaf_length_error","if not f.x.lower.resolved.ok","if false"),
    ("la_leaf_length_error","if not f.y.lower.resolved.ok","if false"),
    ("la_leaf_length_error","if not f.x.upper.resolved.ok","if false"),
    ("la_leaf_length_error","return f.y.upper.resolved.diagnostic","return 0"),
    ("la_leaf_read_em","x.diagnostic!=0 or y.diagnostic!=0","false"),
    ("la_leaf_length_error","if f.padding_error!=0","if false"),
    ("la_leaf_read_em","f.sizing.em_inline","f.sizing.em_block"),
    ("la_leaf_read","if hit.found","if false"),
    ("la_leaf_layout","if inline_changed or y!=requested.second","if inline_changed"),
    ("la_leaf_layout","if width!=measured.size.first or height!=measured.size.second","if false"),
    ("la_leaf_layout","if floor_kind","if false"),
    ("la_leaf_install","not f.fresh","f.fresh"),
    ("la_leaf_install","or f.y.fixed.definite","or false"),
    ("la_leaf_install","result.scroll=la_leaf_scroll(f)","result.scroll=false"),
    ("la_leaf_block_start","f.padding.right","f.padding.left"),
    ("la_leaf_intrinsic_space","input.ignore_inline_bounds","false"),
    # Independent audits and both observed implementation failures.
    ("la_leaf_has_keyword", "a<=3", "a<=4"),
    ("la_leaf_has_keyword", "b<=3", "b<=4"),
    ("la_leaf_has_keyword", "c<=3", "c<=4"),
    ("la_leaf_install", "lu_add(a: baseline.raw, b: la_leaf_block_start(f))", "baseline.raw+%la_leaf_block_start(f)"),
    ("la_leaf_size_for", " or plan.round_trip", ""),
    ("la_leaf_extent", "lu_add(a: lu_add(a: lu_add(a:, b:), b: c), b: d)", "a+%b+%c+%d"),
    ("la_leaf_used", "lu_add(a: raw, b: bounds.edge)", "raw+%bounds.edge"),
    ("la_leaf_plan", " and not f.intrinsic", ""),
    ("la_leaf_bounds", "if not default_min:", "if true:"),
    ("la_leaf_wire_length", "0x7fffffff", "0xffffffff"),
    ("la_leaf_wire_length", "((flags>>32)&0x7fffffff)==0", "true"),
    ("la_leaf_plan", "and la_leaf_default_min(f.y.lower)", "or la_leaf_default_min(f.y.lower)"),
    ("la_leaf_table_edit", "if result.len<3:", "if result.len<3 or keep>0xffffffff:"),
    # Surviving kmutate cases.
    ("la_leaf_memo_record", "m.size.first!=m.inline_sizes.max_content", "false"),
    ("la_leaf_answer_inline", "tag==LA_LEAF_SIZING_BLOCK_TEXT", "tag!=LA_LEAF_SIZING_BLOCK_TEXT"),
    ("la_leaf_intrinsic_space", "definite: false", "definite: true"),
    ("la_leaf_grow_undo", "depth==0xffffffff", "false"),
    ("la_leaf_apply_block_offer", "ok: true, diagnostic: 0, value: la_leaf_some", "ok: false, diagnostic: 0, value: la_leaf_some"),
    ("la_leaf_plan", "not y.known.present or", "y.known.present or"),
    ("la_leaf_has_keyword", "b<=3", "b<3"),
    ("la_leaf_has_keyword", "c<=3", "c<3"),
    ("la_leaf_prepare", "not natural and f.border_box", "not natural or f.border_box"),
    ("la_leaf_prepare", "if seed.replaced:", "if true:"),
    # Independent review of the integrated leaf at 549c1a092f.
    ("la_leaf_bounds", "la_leaf_max(a: zero_lower.raw, b: 0)", "zero_lower.raw"),
    ("la_leaf_transfer", "la_leaf_max(a: transferred, b: 0)", "transferred"),
    ("la_leaf_scrollable", " or v==LA_OVERFLOW_HIDDEN", ""),
    ("la_leaf_keywords", "la_leaf_or(value: available, fallback: 0)", "la_leaf_or(value: available, fallback: 1)"),
    ("la_leaf_table_edit", "links[0]>0xfffffffc", "links[0]>0xfffffffd"),
    ("la_leaf_keywords", " and a.size.auto_value", ""),
]

def mutate(src,folder,rows,script):
    mutants=folder/"mutants"
    mutants.mkdir(exist_ok=True)
    refused=[]
    survivors=[]
    def attempt(item):
        i,(name,old,new)=item
        work=mutants/str(i+1)
        work.mkdir(exist_ok=True)
        start=src.index("fn "+name+"(")
        end=src.find("\nfn ",start+1)
        func=src[start:end]
        assert old in func,(name,old)
        path=work/"seed.lsrk"
        path.write_text(src[:start]+func.replace(old,new,1)+src[end:])
        target=work/"seed.wasm"
        build(path,"wasm32",["-o",target])
        p=subprocess.run(["node",script,target,rows],text=True,capture_output=True)
        if p.returncode==2 and "leaf mismatch" in p.stderr:
            return dict(seed=i+1,function=name,replace=old,by=new,output=p.stderr.strip())
        elif p.returncode==0:
            return (i+1,name,old)
        else:
            raise RuntimeError(p.stderr)
    with ThreadPoolExecutor(max_workers=2) as pool:
        for i,result in enumerate(pool.map(attempt,enumerate(SEEDS)),1):
            if isinstance(result,dict):
                refused.append(result)
            else:
                print("survived",result)
                survivors.append(result)
            if i%10==0: print(i,"mutations checked")
    assert not survivors,survivors
    return refused
