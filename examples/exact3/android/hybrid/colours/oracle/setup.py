TARGETS=["--lib","--test","material","--test","dynamic_colours"]

def install(pkg,oracle):
    load=lambda n:(oracle/"adapter"/(n+".rs")).read_text()
    p=pkg/"src/material.rs"
    s=p.read_text()
    p.write_text(s[:s.index("/// Snapshot one node")]+"use crate::ah_k as k;\n"+load("store")+load("traversal")+load("material"))
    lib=pkg/"src/lib.rs"
    s=lib.read_text()
    assert "sent_scopes: HashMap<u32, material::ScopeKey>" in s
    lib.write_text(s.replace("sent_scopes: HashMap<u32, material::ScopeKey>","sent_scopes: material::ScopeStore").replace("sent_scopes: HashMap::new()", "sent_scopes: material::ScopeStore::new()"))
    p=pkg/"src/dynamic_colours.rs"
    s=p.read_text()
    state=s[s.index("/// Session-owned dynamic colour state"):s.index("impl DynamicColourState {")]
    state=state.replace("accent_text_nodes: BTreeMap<u32, Vec<u32>>","accent_text_nodes: Chains")
    state=state.replace("accent_ancestors: HashMap<u32, HashSet<u32>>","accent_ancestors: Subscribers")
    s=(s[:s.index("#[inline]\npub(crate) const fn argb_to_rgba")]+state+
       load("index")+load("palette")+
       s[s.index("pub(crate) struct PaintChannels"):s.index("#[inline]\nfn scale_argb_alpha")]+
       load("changes")+load("convert"))
    p.write_text(s)
    import re
    calls=set()
    for unit in ["material","dynamic_colours"]:
        calls.update(re.findall(r"\bk::(ah_\w+)\(",(pkg/f"src/{unit}.rs").read_text()))
    # The luminance check exercises the exported math routine directly.
    assert calls|{"ah_colour_luminance"}==set(FAULTS),(calls-set(FAULTS),set(FAULTS)-calls)
    return FAULTS

FAULTS={key:(val,target,test) for key,val,target,test in [
    ("ah_scope_capture","true","exact_android","ah_removed_scope"),
    ("ah_scope_remove","0","exact_android","ah_removed_scope"),
    ("ah_colour_removed","7","exact_android","ah_subscription_replaced"),
    ("ah_colour_interest","0","exact_android","ah_subscription_replaced"),
    ("ah_colour_wave","0","exact_android","ah_subscription_replaced"),
    ("ah_colour_backdrop","u32::MAX","dynamic_colours","translucent_accent_resolves"),
    ("ah_accent_reset","true","exact_android","ah_subscription_clear"),
    ("ah_accent_change","1","exact_android","ah_subscription_replaced"),
    ("ah_accent_members","0","exact_android","ah_subscriber_order"),
    ("ah_index_count","0","exact_android","ah_subscription_clear"),
    ("ah_index_get","0","exact_android","ah_subscription_clear"),
    ("ah_material_background_rgba","0","exact_android","ah_material_entries"),
    ("ah_material_fallback","false","material","liquid_glass_materials"),
    ("ah_effective_scope","0","material","color_scheme_scope"),
    ("ah_scope_store","0","material","color_scheme_scope"),
    ("ah_scope_delta","0","material","color_scheme_scope"),
    ("ah_walk_append","0","material","color_scheme_scope"),
    ("ah_walk_next","0","material","color_scheme_scope"),
    ("ah_walk_view","0","material","color_scheme_scope"),
    ("ah_scope_visit","0","material","color_scheme_scope"),
    ("ah_dynamic_colours_from_words","false","exact_android","unpainted_inner_accent_scope"),
    ("ah_dynamic_colours_set_dynamic_palette","-1","dynamic_colours","dynamic_palette_resolves"),
    ("ah_dynamic_colours_role","0","dynamic_colours","unstyled_text_inside"),
    ("ah_role_follows_accent","false","dynamic_colours","colour_scope_dark"),
    ("ah_colour_resolve","0","dynamic_colours","dynamic_palette_resolves"),
    ("ah_colour_surface","0","dynamic_colours","translucent_accent_resolves"),
    ("ah_colour_text_role","0","dynamic_colours","native_button_symbol"),
    ("ah_colour_paint","0","dynamic_colours","dynamic_palette_resolves"),
    ("ah_colour_change","0","exact_android","ah_subscription_replaced"),
    ("ah_colour_luminance","0","exact_android","ah_material_entries"),
]}

def extra(pkg,oracle):
    with (pkg/"src/dynamic_colours.rs").open("a") as out:
        out.write("\n"+(oracle/"change_test.rs").read_text())
        out.write("""
#[test]
fn ah_subscriber_order(){
    let mut state=DynamicColourState::default();
    state.set_accent_text(8,vec![8,3,0]);
    state.set_accent_text(5,vec![5,3,0]);
    assert_eq!(state.accent_ancestors.members(3).collect::<Vec<_>>(),[5,8]);
}
""")
    with (pkg/"src/material.rs").open("a") as out:
        out.write("""
#[test]
fn ah_removed_scope(){
    let mut snap=Snapshot::default();
    for table in [Table::ColourScope,Table::Node] {
        let mut history=ScopeStore::new();
        history.put_row(44,[2,1,1,1]);
        record_whole_scope(&snap,44,&mut history);
        assert_eq!(history.get_row(44),Some([2,1,1,1]));
        let mut rev=Revision::default();
        rev.removals.push(exact_scene::Removal::new(44,table as u32));
        collect_scope_invalidations(&snap,&rev,&[],&mut history);
        assert!(history.is_empty());
    }
}
#[test]
fn ah_material_entries(){
    let mat=Material{material:1,..Default::default()};
    assert_eq!(material_background_rgba(&mat,false),Some(0xffffff80));
    assert_eq!(k::ah_colour_luminance(0xffffff).unwrap(),1f32.to_bits());
}
""")

def prepare(pkg,oracle):
    p=pkg/"src/material.rs"
    s=p.read_text().replace("fn apply_material_fallback(","fn rust_fallback(").replace("fn effective_dark(","fn rust_dark(")
    helpers=(oracle/"adapter/material.rs").read_text()
    s+="\nuse crate::dynamic_colours::capture;\n"+helpers[:helpers.index("pub(crate) fn effective_dark")]
    s+=helpers[helpers.index("pub(crate) fn mat("):helpers.index("pub(crate) fn material_background_rgba")]
    p.write_text(s+(oracle/"material.rs").read_text()+"\n"+(oracle/"store.rs").read_text())
    p=pkg/"src/dynamic_colours.rs"
    s=p.read_text().replace("fn resolve_role_argb(","fn rust_resolve(").replace("fn resolve_effective_accent_surface_argb(","fn rust_surface(")
    helpers=(oracle/"adapter/convert.rs").read_text()
    s+="\nfn surface_rows(snap:&Snapshot,node:u32,include:bool,host:bool)->Vec<u32>{\n"
    s+=helpers[helpers.index("    let mut rows ="):helpers.index("    k::ah_colour_surface(")]+"rows\n}\n"
    s+=(oracle/"trace.rs").read_text()
    p.write_text(s+"\n"+(oracle/"change_test.rs").read_text())
    return TARGETS

def trace_counts(work):
    # Calls are independent. Identical repetitions in the Rust suite
    # supply the same differential and can arrive in hash-table order.
    p=work/"trace.txt"
    rows=p.read_text().splitlines()
    unique=sorted(set(rows))
    p.write_text("\n".join(unique)+"\n")
    return dict(observed=len(rows),unique=len(unique))

CHANGES=[
    ("bank[p+4]=row.light","bank[p+4]=row.dark"),
    ("if (id&mask)!=0: return 2","if (id&mask)!=0: return 1"),
    ("if op==4: return bank[0]","if op==4: return 0"),
    ("bank[parent]=bank[other]","bank[parent]=0"),
    ("bank[2]=fork","bank[2]=0"),
    ("(bank.len-4)/6<=2*bank[0]","(bank.len-4)/6<2*bank[0]"),

    ("if n==7: rgba=","if n==8: rgba="),
    ("button<9 or button>12","button<10 or button>12"),
    ("paint[i]=0x3f000000","paint[i]=0x3f800000"),
    ("if chain[p+1]==1: return 0","if chain[p+1]==0: return 0"),
    ("if old[0]!=next[0]: flags+=1","if old[0]==next[0]: flags+=1"),
    ("if accent and not follows: return 5","if accent and not follows: return 7"),
    ("words.len!=24 or dst.len<24","words.len<24 or dst.len<24"),
    ("if roots: return 2","if roots: return 1"),
    ("return words[12+role]","return words[role]"),
    ("return 38*256+4","return 39*256+4"),
    ("let threshold: f32=0.17912878","let threshold: f32=0.20"),
    ("b*(255-alpha)+127","b*(255-alpha)+0"),
    ("if saw: overlay=true","if saw: overlay=false"),
    ("if tint!=0: return 0","if tint==0: return 0"),
    ("if uses: return 14","if uses: return 13"),
]

CHANGES.extend([
    ("table==node and not present","table==node and present"),
    ("table==scope: return 1","table==scope: return 0"),
    ("if table==tables[i]: return i","if table==tables[i]: return 7"),
    ("if ink==8: return 3","if ink==8: return 1"),
    ("if roles[i]==8: return 3","if roles[i]==8: return 1"),
    ("if slot==4: return 2","if slot==4: return 1"),
    ("id:changed[i],mask:1","id:changed[i],mask:2"),
    ("if publish==0: continue","if publish==0: return 0"),
    ("let id=reverse[2+2*(start+j)]","let id=reverse[1+2*(start+j)]"),
    ("if n<4: size=10","if n<4: size=9"),
])

CHANGES.append(("return scheme!=0 or accent!=0","return scheme!=0 and accent!=0"))


def provider_evidence(work):
    from pathlib import Path
    import runpy
    root=Path(__file__).resolve().parents[2]
    control=runpy.run_path(str(root/"colours/oracle/sweep.py"))
    return {"sweeps":control["verify"](root)}
