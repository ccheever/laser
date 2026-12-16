from pathlib import Path
folder=Path(__file__).parent
support = ["vendor/tables/"+p+".lsrk" for p in ("gen_bidi","gen_lb","gen_script","gen_grapheme","trie","bidi","lb","script")]
support = ["vendor/base/007/text.lsrk"] + support + ["vendor/tables/grapheme.lsrk","shared.lsrk",
    "flow/whitespace.lsrk","core/work.lsrk","core/grapheme.lsrk","core/linebreak.lsrk",
    *["shared/"+n+".lsrk" for n in ("flow","columns","levels","isolates","breaks","checkpoints","projection")],
    *["bidi/"+p for p in (folder.parent/"native.txt").read_text().splitlines()]]

def group_source():
    """Keep the group replay in dependency order, including private stream."""
    from groups import members,fragment,here
    stream=here/"bidi/stream.lsrk"
    paths=[here/p for p in support]
    paths.remove(stream)
    paths.extend(members("bidi"))
    paths.append(stream)
    return "\n".join(fragment(p) for p in paths)

def owners():
    import json, runpy
    from run import run,scratch,here
    source=group_source()
    build=runpy.run_path(str(folder/"build.py"))["build"]
    proof={"direction":build(run,scratch,source,"te_direction","TeDirectionOwner",folder.parent/"owner.lsrk")}
    proof["css"]=build(run,scratch,source,"te_css","TeCssOwner",folder.parent/"css_owner.lsrk")
    (scratch/"bidi_owners.json").write_text(json.dumps(proof))

probes = {"classes":"bidi.rs", "seq":"bidi/sequence.rs","css":"linebreak/css.rs"}
bypassed = ["Bidi class predicates, controls, checkpoint equality, canonicalization, implicit levels",
            "Isolating run sequence W1 to W7 and N0 to N2", "CSS cluster break decisions and tailoring"]
mutations = []

def stage(engine):
    owners()
    # The parent harness already passes -L dependency for transitive
    # libraries. Tell Cargo where the generated direct owner crates live.
    (engine.parent/"build.rs").write_text(
        'fn main(){println!("cargo:rustc-link-search=crate={}",env!("TMPDIR"));}\n')
    adapter=folder/"adapter"
    path=engine/"work.rs"
    path.write_text(path.read_text().replace("\n    steps: u8,","\n    pub(crate) steps: u8,"))
    path=engine/"bidi.rs"
    raw=path.read_text()
    raw=(raw[:raw.index("fn isolate(")]+(adapter/"bidi.rs").read_text()
         +raw[raw.index("#[derive(Clone, Debug, PartialEq, Eq)]"):])
    raw=raw[:raw.index("        (self.base, self.strong")]+"""        let fields=|c:&Self|[c.base as u32,c.strong as u32,c.level as u32,c.resolved as u32];
        engine_k::te_checkpoint_compatible(&fields(self),&fields(other)).unwrap()
"""+raw[raw.index("    }\n}",raw.index("fn compatible(")):]
    raw=raw.replace("mod sequence;", "")
    raw=(raw[:raw.index("    pub fn level(")]+(adapter/"columns.rs").read_text()
         +raw[raw.index("    pub fn line("):raw.index("enum VisualPhase")]
         +(adapter/"visual.rs").read_text()
         +raw[raw.index("/// Resolve one P1"):raw.index("const ASCII_BIDI")]
         +(adapter/"paragraph.rs").read_text()+raw[raw.index("#[cfg(test)]\nmod tests"):])
    path.write_text(raw)
    path=engine/"linebreak/css.rs"
    raw=path.read_text()
    items=engine/"items.rs"
    items.write_text(items.read_text().replace("    ch_and_tag: u32,", "    pub(crate) ch_and_tag: u32,"))
    history=(adapter/"history.rs").read_text()
    if "inner: k::TeBreakState" in (engine/"linebreak.rs").read_text():
        history="""fn pack(s:BreakState)->[u32;3] {
    let mut row=[0;3];
    assert!(engine_k::te_lb_write(&s.inner,&mut row,0).unwrap());
    row
}
fn unpack(row:&[u32])->BreakState{ BreakState::from(engine_k::te_lb_restore(row[0],row[1],row[2]).unwrap()) }
"""
    header=raw[:raw.index("pub fn css_breaks(")]
    header=header[:header.index("white_space: if")]+"""white_space: [WhiteSpace::Normal,WhiteSpace::Nowrap,WhiteSpace::Pre,WhiteSpace::PreWrap,WhiteSpace::PreLine,WhiteSpace::BreakSpaces][engine_k::te_css_config(s.white_space as u32,s.text_wrap==exact_layout::TextWrap::Nowrap).unwrap() as usize],
            """+header[header.index("line_break: s.line_break"):]
    tests=raw[raw.index("#[cfg(test)]\n#[test]"):raw.index("async fn breaks_in_flow(")]
    path.write_text(header+history+(adapter/"css.rs").read_text()+(adapter/"private.rs").read_text()+tests)

mutations = [
    ("overflow_isolate", "else if q[0]==0: q[1]+=1", "else: q[1]+=1"),
    ("trailing_places", "abs<q[9]", "abs<=q[9]"),
    ("ascii_punctuation", "before>=33", "before>33"),
    ("removed", "or c==TT_BC_BN","or c==TT_BC_B"),
    ("isolate", "or c==TT_BC_FSI","or c==TT_BC_PDF"),
    ("direction", "if (level&1)==0: return TT_BC_L","if (level&1)!=0: return TT_BC_L"),
    ("canonical", "0x2329: return 0x3008","0x2329: return 0x3009"),
    ("implicit", "cls==TT_BC_AN: return 2", "cls==TT_BC_AN: return 1"),
    ("controls","0x2069202c202d2068","0x2069202c202e2068"),
    ("checkpoint", "if a[i]!=b[i]", "if a[i]==b[i]"),
    ("nsm","if c==TT_BC_NSM:", "if c==TT_BC_BN:"),
    ("arabic", "q[6]==TT_BC_AL", "q[6]==TT_BC_R"),
    ("comma","a==TT_BC_AN and t.at(i).cls==TT_BC_CS", "a==TT_BC_AN and t.at(i).cls==TT_BC_ES"),
    ("currency","if t.at(i).cls==TT_BC_ET:", "if false:"),
    ("depth","q[9]==63","q[9]==62"),
    ("preceding","q[14]!=q[11]", "q[14]==q[11]"),
    ("neutral","before!=te_seq_strong(after)", "before==te_seq_strong(after)"),
    ("budget","or budget==0", "or budget==1"),
    ("capacity","count>t.len","count>=t.len"),
    ("forced","te_css_hard(a): return 1", "te_css_hard(a): return 3"),
    ("end","after==0xffffffff: return 3","after==0xffffffff: return 1"),
    ("wrap","row[8]==1 or row[8]==2","row[8]==1 or row[8]==3"),
    ("emergency","row[11]!=0","row[11]==0"),
    ("sa","return row[7]!=0","return row[7]==0"),
    ("loose","let loose=line==1","let loose=line==2"),
    ("digit","te_css_alnum(row[2])","not te_css_alnum(row[2])"),
    ("uax","return row[6]!=0","return row[6]==0"),
]
probes["visual"]="bidi.rs"
bypassed.append("VisualOrder L1 reset, X9 search and L2 reorder")
mutations += [
    ("visual_reset","cls!=TT_BC_WS or q[10]==0","cls!=TT_BC_WS or q[10]!=0"),
    ("visual_order","q[14]<q[15]","q[14]>q[15]"),
    ("visual_seek","source==255 and q[18]>0","source!=255 and q[18]>0"),
    ("visual_hyphen","abs==q[5]","abs!=q[5]"),
    ("visual_capacity","q[2]>cells.len","q[2]>=cells.len"),
]

probes["embedding"]="bidi.rs"
bypassed.append("X1 through X8 embedding and override stack, explicit checkpoint eligibility")
def observe(engine):
    path=engine/"bidi.rs"
    s=path.read_text()
    point="    let mut active = Vec::with_capacity(n);"
    assert s.count(point)==1
    s=s.replace(point, """    TE_EMBED.with(|v| {
        let mut row=vec![base as u32];
        for i in 0..n {
            row.extend([chars[i] as u32,fsi[i].map_or(u32::MAX,|c|c as u32),
                levels[i] as u32|((types[i] as u32)<<8)|((checkpoints.iter().any(|&(j,_)|i==j) as u32)<<16)]);
        }
        v.set(row)
    });
"""+point)
    css=engine/"linebreak/css.rs"
    tests=(engine.parent/"tests/css_text_and_shaping.rs").read_text()
    marked=tests.split("for marked in [",1)[1].split("] {",1)[0]
    pack=(folder/"adapter/history.rs").read_text().split("fn pack",1)[1].split("fn unpack",1)[0]
    css.write_text(css.read_text()+"\nfn pack"+pack+"\nconst TE_MARKED:&[&str]=&["+marked+"];\n")
    fixture=(engine.parent/"tests/unicode_conformance.rs").read_text()
    s+=fixture[fixture.index("fn representative("):fixture.index("fn check_bidi_classes(")].replace("fn representative(","fn te_representative(")
    path.write_text(s+'\nstd::thread_local!{static TE_EMBED:std::cell::Cell<Vec<u32>>=Default::default();}\n')

mutations += [
    ("override","if c==TT_BC_RLO: dir=2","if c==TT_BC_RLO: dir=1"),
    ("embedding_limit","next<=125","next<125"),
    ("isolates","else if q[2]>0","else if q[2]>1"),
    ("bracket_overflow","if q[3]==63:", "if q[3]==62:"),
    ("checkpoint_depth","if q[3]==0 and (c==TT_BC_L", "if q[4]!=0 and (c==TT_BC_L"),
    ("base","or base>1 or","or base>=1 or"),
]
mutations.append(("visual_init","q[13]=126","q[13]=0"))

probes["paragraph"]="bidi.rs"
bypassed.append("Whole paragraph and resume, fast LTR, X9 links, sequences, scatter and publication")

probes.update(tailor="linebreak/css.rs",projection="linebreak/css.rs")
bypassed.append("CSS tokenization, requests, word offsets, projection, restart snapshots and restoration")

mutations += [
    ("first_strong","if j.first==255:", "if j.first!=255:"),
    ("pair","if runs.at(next).visited==0:","if false:"),
    ("resume","q[2]=j.restart","q[2]=TT_BC_L"),
    ("compact","if not keep: mask=3","if keep: mask=3"),
    ("pure","phase==2 or c!=TT_BC_NSM","phase==2 or c==TT_BC_NSM"),
    ("page_charges","3*te_bidi_parts(n))\n\t\t\t\t\tif j.ascii","2*te_bidi_parts(n))\n\t\t\t\t\tif j.ascii"),
    ("projection","and te_slot_outside(slot)","and te_slot_place(slot)"),
    ("hanging","prev.space==3\n", "prev.space==2\n"),
    ("split","r.split=r.place","r.split=0"),
    ("forced_map","r.tail=r.before","r.tail=0"),
    ("history","lookahead: id+1, restart: id","lookahead: id, restart: id"),
    ("words","words.at(base)==byte","words.at(base)!=byte"),
    ("request","if j.sa!=0:","if j.sa==0:"),
    ("generation","j.pending!=generation","j.pending==generation"),
    ("cj","strict: te_project_strict(rows: map, index: j.pos)","strict: false"),
    ("nowrap","if nowrap: return 1","if nowrap: return 2"),
]
release_cases=True
