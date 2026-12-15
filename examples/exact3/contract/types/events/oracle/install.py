"""Install only the finished modules in a disposable copy."""
import shutil

def install(src,group,original_src):
    for p in (group/"oracle/adapter").glob("*.rs"):
        shutil.copy(p,src/p.name)
    with (src/"lib.rs").open("a") as f:f.write("\nmod ev;\n")
    import json,re
    shutil.copy(group/"oracle/command_input.rs",src)
    terms=re.search('CT_EV_TERMS: Slice\\[u8\\]=b"([^"]+)"',(group/"roster.lsrk").read_text())[1].split('|')[:-1]
    with (src/"ev.rs").open("a") as f:
        f.write('\npub(crate) const TERMS:&[&str]=&'+json.dumps(terms)+';\n')

    shutil.copy(group/"oracle/message_input.rs",src)
    handlers=re.search('CT_EV_HANDLERS: Slice\\[u8\\]=b"([^"]+)"',(group/"roster.lsrk").read_text())[1].split('|')
    s=(original_src/"payload.rs").read_text()
    test=s[s.index("#[test]"):]
    with (src/"payload.rs").open("a") as f:
        f.write('\n/// The recognized handler attributes.\npub const HANDLERS:[&str;'+str(len(handlers))+']='+json.dumps(handlers)+';\n'+test)
    shutil.copy(group/"oracle/resource_input.rs",src)
    raw=(original_src/"failure.rs").read_text()
    signature=raw[raw.index("/// The authored identity"):raw.index("impl Scope")]
    with (src/"failure.rs").open("a") as f:f.write("\n"+signature)
