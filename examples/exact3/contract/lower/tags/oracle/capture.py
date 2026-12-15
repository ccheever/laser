"""Harvest match keys and fixtures. All answers come from the Rust implementation."""
from pathlib import Path
import os,shutil,re,subprocess

here=Path(__file__).resolve().parent
tree=Path(os.environ['RUST_TREE']).resolve()
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
rust=tree/'contract/lower/src'

def section(text,start,end):
    return text[text.index(start):text.index(end,text.index(start))]

def prepare(work):
    s=(rust/'tags.rs').read_text()
    keys=[]
    for group,start,end in [('tag','pub fn tag(','pub(crate) fn paragraph'),
                            ('attr','pub fn attr(','pub fn renamed('),
                            ('rename','pub fn renamed(','pub(crate) fn validate_list'),
                            ('html','pub(crate) fn html_tag(','pub(crate) fn check_exclusion')]:
        arms=section(s,start,end)
        arms=re.sub(r'//[^\n]*','',arms)
        patterns=re.findall(r'^        ((?:"[^"]+"\s*\|\s*)*"[^"]+")\s*=>',arms,re.M)
        assert arms.count('=>')>=len(patterns)
        for k in re.findall(r'"([^"]+)"',' '.join(patterns)):
            keys.append(group+'\t'+k)
    assert len(set(keys))==len(keys)
    (work/'keys.tsv').write_text('\n'.join(keys)+'\n')
    private=section(s,'pub(crate) fn paragraph','/// What a prop attribute')
    private+=section(s,'pub(crate) fn html_tag(','/// Exclusions wrap')
    private+=section(s,'pub(crate) fn validate_list(','/// The attributes `head`')
    private+=section(s,'pub(crate) fn check_exclusion(','/// Host transforms')
    private+=section(s,'pub(crate) fn flex_container','impl crate::Lowerer')
    private+=section(s,'pub(crate) fn host_transform_recipients','/// How an element is a flex')
    private+="impl crate::Lowerer<'_> {\n" +s[s.index('    pub(crate) fn link_colour'):]
    (work/'private.rs').write_text(private)
    shutil.copyfile(here/'trees.rs',work/'trees.rs')
    shutil.copyfile(here/'adapter/tree.rs',work/'tree.rs')
    shutil.copyfile(rust/'overflow.rs',work/'overflow.rs')
    for name in ['spelling','roles','error']:
        shutil.copyfile(rust/(name+'.rs'),work/(name+'.rs'))
    (work/'numbers.rs').write_text(section((rust/'values.rs').read_text(),
                                          'pub(crate) fn numeric_literal','fn whole_i64'))
    shutil.copyfile(here/"validators.rs",work/"validators.rs")
    shutil.copyfile(here/"adapter/attrs.rs",work/"attrs.rs")
    shutil.copyfile(here/'capture.rs',work/'capture.rs')
    deps=dependencies()
    subprocess.run(['rustc','--edition=2024','-O','-C','panic=abort',work/'capture.rs',
                    *deps,'-o',work/'capture'],cwd=tree,check=True)
    data=subprocess.check_output([work/'capture'],cwd=work,text=True)
    (work/'answers.tsv').write_text(data)
    return data


def dependencies():
    paths=[target/'release/deps',*sorted(target.glob('release/build/*/*/out'))]
    deps=[arg for d in paths for arg in ('-L',f'dependency={d}')]
    for name in ['contract_lower','contract_syntax','exact_kernel_style']:
        deps.extend(['--extern',f'{name}={target}/release/lib{name}.rlib'])
    return deps


def generate(work):
    from bypass import instrument,refusals
    keys=instrument(work,here,all_adapter_calls=True)
    s=(rust/'tags.rs').read_text()
    binding=section(s,'    pub(crate) fn link_color(', '    /// The colour a link')
    (work/'link_color.rs').write_text("use crate::BindingsRow;\nimpl crate::Lowerer<'_> {\n"+binding+"}\n")
    lib=(rust/'lib.rs').read_text()
    implied=section(lib,'pub(crate) const IMPLIED:', ';')+';'
    (work/'implied.rs').write_text(implied)
    shutil.copyfile(here/'bindings.rs',work/'bindings.rs')
    projection=(here/'adapter/valued.rs').read_text()
    (work/'projection.rs').write_text(section(projection,'pub(crate) fn project(', 'pub(crate) fn requires_authored_value'))
    src=(rust/'tags/valued.rs').read_text()
    (work/'admission.rs').write_text(section(src,'enum ValueAdmission','/// Look up an attribute'))
    cmd=['rustc','--edition=2024','-O','-C','panic=abort','--cfg','tag_generate',
         work/'capture.rs',*dependencies(),'-L',work,'-l','static=catalog','-o',work/'generate']
    subprocess.run(cmd,cwd=tree,check=True)
    data=subprocess.check_output([work/'generate'],cwd=work,text=True)
    (work/'generated.log').write_text(data)
    print(data,flush=True)
    result=dict((name,int(n)) for name,n in re.findall(r'^(\w+) (\d+)$',data,re.M))
    assert result.keys()=={'descriptors','valued','spelling','roles','validation','invalid','trees'}
    assert min(result.values())>=1_000_000
    result["skipped_entries_refused"]=refusals(work,keys)
    return result


if __name__=='__main__':
    prepare(Path.cwd())
