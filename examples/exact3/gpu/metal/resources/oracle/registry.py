"""Borrow the pinned manifest implementation, including both stage lookups."""
from pathlib import Path
import re

def reference(src, metal):
    manifest=metal.parents[1]/"manifest/src"
    stage=(manifest/"lib.rs").read_text()
    stage=stage[stage.index("pub struct MetalStage<'a>"):stage.index("mod file;")]
    digest=(manifest/"hash.rs").read_text()
    digest=digest[digest.index("pub fn sha256("):]
    resources=(metal/"resources.rs").read_text()
    literals=re.findall(r'"([^"\n]+)"',resources)
    messages=[]
    for i,prefix in enumerate(["injected allocation", "Metal buffer allocation", "Metal texture allocation",
            "Metal mip texture", "Metal sampler allocation", "Metal pipeline completion", "missing Metal stage",
            "Metal vertex slot", "missing function", "Metal depth state", "missing Metal variant",
            "missing Metal compute"]):
        text,={s for s in literals if s.startswith(prefix)}
        messages.append(f'{i} => format!("{text}"),')
    assert '"prepared vertex function"' in (metal/"archive.rs").read_text()
    messages.append('12 => "prepared vertex function".into(),')
    archive=(metal/"archive.rs").read_text()
    key=archive[archive.index("#[derive(PartialEq, Eq, PartialOrd, Ord)]\npub(super) struct PipelineKey"):archive.index("impl PipelineKey {")]
    src=src.replace("// PIPELINE_KEY",key.replace("pub(super) ","")+Path("oracle/adapter/key.rs").read_text())
    return (src.replace("// ORIGINAL STAGE",stage).replace("// ORIGINAL HASH",digest)
               .replace("// ADAPTER",Path("oracle/adapter/registry.rs").read_text())
               .replace("// MESSAGES","\n".join(messages)))
