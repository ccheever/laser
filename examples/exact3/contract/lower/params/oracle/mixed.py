"""Extra differential probe after check.sh, using the same native K."""
import os
import shutil
import check

build = check.work
if (build/'params.lsrk').read_text() != check.library():
    raise RuntimeError('Rerun check.sh with the current K sources')
probe = check.target / 'cl_params_mixed'
probe.mkdir(exist_ok=True)
os.environ['TMPDIR'] = str(probe)
os.environ['CL_ADAPTER'] = str(check.oracle/'adapter')
for path in [build/'cargo.log', build/'libparams.a', *build.glob('*.rs')]:
    shutil.copyfile(path, probe/path.name)

# Share the harness imports, ABI and reference excerpts. Only the driver changes.
source = (probe/'generated.rs').read_text()
assert source.count('fn main() {') == 1
driver = source.replace('fn main() {', 'fn original() {')
# Compare the actual installed visitor with the original private Rust walk.
# Restrict the tag predicate in both to the same fixture vocabulary.
import re
import runpy
src = check.tree / 'contract/lower/src'
overlay = probe / 'projection'
lower = overlay / 'contract/lower/src'
(lower/'params').mkdir(exist_ok=True, parents=True)
for name in ['motion','params','params/rewrite','scale','var_tokens']:
    shutil.copyfile(src/(name+'.rs'),lower/(name+'.rs'))
runpy.run_path(str(check.oracle/'adapter/run.py'))['install'](lower,check.tree,overlay)

def visitor(path):
    rewrite=(path/'params/rewrite.rs').read_text()
    variables=(path/'var_tokens.rs').read_text()
    def item(text, name):
        return re.search(r'(?ms)^'+name+r'\b.*?^}',text)[0]
    parts=['use super::*;', '#[derive(Clone,Copy)]', item(rewrite,'struct At'),
           item(rewrite,'enum Part'), re.search(r"(?m)^type Visit.*;",rewrite)[0]]
    for name in ['texts','walk','found','symbolic','leftmost','source_parts']:
        parts.append(item(rewrite,'fn '+name))
    parts.append(item(variables,'fn mentions'))
    if path==lower:
        parts += ['#[derive(Default)]', item(rewrite,'struct ParamVisits'),
                  item(rewrite,'impl ParamVisits'),item(rewrite,'fn occurrence_ids'),
                  item(rewrite,'fn source_projection'),item(variables,'fn carried_visits'),
                  item(variables,'fn carried_ids')]
    else:
        parts += [item(variables,'fn is_carried_candidate')]
    parts.append('''
    pub fn trace(mut e: Expr,value: bool) -> (Vec<Event>,Expr,Vec<(u32,Expr)>) {
        let mut observed=vec![];
        texts(&mut e,value,&mut |text,a|{
            observed.push((text.clone(),a.glued,a.quote,a.span,a.value,a.quoted));
            text.push_str(" edited");
        });
        let mut sources=vec![];
        source_parts(&mut e,&mut |part,role| sources.push((role as u32,part.clone())));
        (observed,e,sources)
    }
    ''')
    if path==lower:
        parts.append('pub fn selected(rows: &[Node],own: &[Span])->Vec<u32>{carried_visits(rows,own,None)}')
    else:
        parts.append('''
        pub fn selected(rows: &[Node],own: &[Span])->Vec<u32>{
            let set=own.iter().copied().collect();
            let mut result=vec![];
            let mut n=0;
            for node in Node::walk(rows){
                if let Node::Element{attrs,..}=node{
                    for a in attrs{
                        if is_carried_candidate(a,&set){result.push(n)}
                        n+=1;
                    }
                }
            }
            result
        }''')
    motion=(path/'motion.rs').read_text()
    parts.extend([item(motion,'fn text'),item(motion,'fn rewrite'),
                  'type Named = Vec<(Span, Vec<String>)>;'])
    if path==lower:
        parts.extend(['#[derive(Default)]',item(motion,'struct MotionTree'),
                      item(motion,'impl MotionTree'),item(motion,'fn template'),
                      item(motion,'fn motion_visit')])
    parts.append("""
    pub fn sites(mut e: Expr) -> (Expr, Named) {
        let mut result=vec![];
        let tokens=[("param.a".to_owned(),"500ms".to_owned()),("ease.in".into(),"linear".into())];
        rewrite(&mut e,&tokens,&mut result);
        (e,result)
    }
    """)
    if path==lower:
        parts[-1]=parts[-1].replace('rewrite(&mut e,&tokens,&mut result);',"""
            let mut a=Attr{name:"animation".into(),value:e,span:Span::default(),written:true};
            result=live::timed(&mut a,None,&tokens);
            e=a.value;
        """)
    params=(path/'params.rs').read_text()
    if path==lower:
        parts += [item(params,'fn probe_'+name) for name in ['stem','plan','tables']]
        start=params.index("    let stem = probe_stem(")
        end=params.index("    let n = wire.0.len();",start)
        make=params[start:end]+"    probe_tables(design, changes, &stem)"
    else:
        start=params.index("    // The dial readers' stem:")
        end=params.index('probe = exact_forma::params::laid',start)
        make=params[start:end]+"""
            probe
        };
        probe(changes)
        """
    parts.append("""
    pub fn build(design:&exact_forma::Design, changes:&[(usize,&exact_forma::At<String>)]) ->exact_forma::Design {
    """+make+"\n}")
    return '\n'.join(parts)
(probe/'before.rs').write_text(visitor(src))
(probe/'after.rs').write_text(visitor(lower))

check.work = probe
check.oracle = probe / 'src'
check.oracle.mkdir(exist_ok=True)
(check.oracle/'mixed.rs').write_text(driver + '\n' + (check.root/'oracle/mixed.rs').read_text())
check.rust('mixed', '-L', '.', '-l', 'static=params')
print(check.run('mixed', './mixed'))
