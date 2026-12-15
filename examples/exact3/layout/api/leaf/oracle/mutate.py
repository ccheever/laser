"""Each change must build and produce an observable disagreement on Wasm."""
import subprocess
from pathlib import Path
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
    ("la_leaf_table_edit","if depth>=capacity","if depth>capacity"),
    ("la_leaf_table_edit","links[1]=as_u64(slot+1)","links[1]=0"),
    ("la_leaf_table_edit","op==LA_LEAF_RESTORE and depth==0","false"),
    ("la_leaf_table_edit","if capacity>keep","if capacity>=keep"),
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
]

def mutate(src,folder,rows,script):
    mutants=folder/"mutants"
    mutants.mkdir(exist_ok=True)
    refused=[]
    survivors=[]
    for i,(name,old,new) in enumerate(SEEDS):
        start=src.index("fn "+name+"(")
        end=src.find("\nfn ",start+1)
        func=src[start:end]
        assert old in func,(name,old)
        path=mutants/"seed.lsrk"
        path.write_text(src[:start]+func.replace(old,new,1)+src[end:])
        target=mutants/"seed.wasm"
        build(path,"wasm32",["-o",target])
        p=subprocess.run(["node",script,target,rows],text=True,capture_output=True)
        if p.returncode==2 and "leaf mismatch" in p.stderr:
            refused.append(dict(seed=i+1,function=name,replace=old,by=new,output=p.stderr.strip()))
        elif p.returncode==0:
            survivors.append((i+1,name,old))
            print("survived",survivors[-1])
        else:
            raise RuntimeError(p.stderr)
        if (i+1)%10==0: print(i+1,"mutations checked")
    assert not survivors,survivors
    return refused
