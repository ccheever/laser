"""Keep the collection oracle and the runtime adapter in separate modules."""
from pathlib import Path
import json

def generate(app,folder,probe=False):
    path=Path(__file__).parent
    raw=(app/"src/selection.rs").read_text()
    a=raw.index("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub(crate) enum OriginCollection")
    b=raw.index("#[derive(Clone, Copy)]\nenum Registry",a)
    prefix="""mod origin_test {
use exact_apple_tool::Result;
use exact_engine_origin::{ClockEntries,CollectionLinks,notebook_write_stamps};
use exact_plan::collection::{Admission,CollectionPlan};
use super::opener;
"""
    src=raw[a:b]
    if probe:
        src=src[:src.index("    pub(crate) fn for_envelope(")]+(path/"adapter/origin_impl.rs").read_text()+"\n}\n"
        src+="\nuse super::at_views;\n"+(path/"adapter/origin.rs").read_text()
        needle="        let mut normalized=Vec::new();"
        assert src.count(needle)==1
        src=src.replace(needle,'        if std::env::var("AT_BYPASS").as_deref()==Ok("selection_wire_origin"){return Err("disabled".into());}\n'+needle)
        for needle,name,result in [
                ("    let plan=opened.plan();","facts","0"),
                ("        let tag=crate::at_bridge::at_selection_origin_kind","kind","Self::Flat"),
                ("        let mut dst=vec![0;128];","check","Ok(self)"),
                ("    let bits=crate::at_bridge::at_selection_origin_recipe","recipe",'("",&[])'),
                ("    let n=crate::at_bridge::at_selection_origin_arguments","arguments",'("",&[])'),
                ("    let mut pair=Vec::new();","suffix","(String::new(),String::new())")]:
            assert src.count(needle)==1
            src=src.replace(needle,'    if std::env::var("AT_BYPASS").as_deref()==Ok("selection_origin_'+name+'"){return '+result+';}\n'+needle)
        src+="\npub(super) fn suffix(entries:ClockEntries)->(String,String){at_origin_suffix(entries)}\n"
    else:
        start=raw.index('    if open != "exact_origin_view_open"')
        end=raw.index('    Ok(((header, swift), router))',start)
        src+="""
pub(super) fn suffix(entries:ClockEntries)->(String,String){
    let (mut header,mut swift)=(String::new(),String::new());
    let open=opener(entries);
"""+raw[start:end]+"    (header,swift)\n}\n"
    cache=folder/"at_origin_fixtures"
    cache.mkdir(exist_ok=True)
    for target in cache.glob("fixture-*.bin"):
        target.unlink()
    src+="const ORIGIN_SCRATCH:&str="+json.dumps(str(cache.resolve()))+";\n"
    (folder/"at_origin.in").write_text(prefix+src+(path/"origin.rs").read_text()+"\n}\n")
