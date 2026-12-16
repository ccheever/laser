"""Install the complete tier dispatch in the disposable catalogue module."""
from pathlib import Path

private_case="catalogue_private_publication_cannot_be_found_by_its_key"
entries={
    "permission":("reads","catalogue_tests.rs","the_tier_admits_a_declared_reader_and_the_catalogue_s_own_publisher"),
    "stamp":("verify","catalogue_tests.rs","catalogue_stamp_refuses_an_incomplete_or_different_publication"),
    **{key:(name,"catalogue_tests.rs",private_case) for key,name in [
        ("private","private_prebuilt"),("products","tier_prebuilt"),
        ("hourly","declared"),("routing","read")]}
}


def instrument(body,kind,target,before,after,bad,condition="true"):
    assert body.count(before)==1 and body.count(after)==1
    expr=before.split(" = ")[1]
    skip=f'{condition} && std::env::var_os("AT_SKIP_{kind}").is_some()'
    replace=f'{condition} && std::env::var_os("AT_REPLACE_{kind}").is_some()'
    body=body.replace(before,f"let {target} = if {skip} {{ {bad} }} else {{ {expr}")
    return body.replace(after,after[:-1]+f" }};\n        let {target} = if {replace} {{ {bad} }} else {{ {target} }};")


def install(source,adapters,probes):
    body=(adapters/"tier.rs").read_text()
    if probes:
        body=instrument(body,"permission","answer","let answer = crate::at_bridge::at_catalogue_reads",
                        '.expect("K reader permission");',"false")
        body=instrument(body,"routing","code","let code = crate::at_bridge::at_catalogue_prepare",
                        '.expect("K tier routing");',"5u32")
        body=instrument(body,"products","n","let n = crate::at_bridge::at_catalogue_tier(",
                        '.expect("K private directory");',"1i64")
        body=body.replace("    at_tier_names(name)\n","    let value = at_tier_names(name);\n    value\n")
        body=instrument(body,"hourly","value","let value = at_tier_names(","name);","false")
        # The private and keyed stamp requests share one ABI. Target each
        # independently so the other remains live during substitution.
        call="let code = crate::at_bridge::at_catalogue_verify"
        end='.expect("K stamp check");'
        assert body.count(call)==body.count(end)==1
        body=body.replace(call,'''let tag = if private { "private" } else { "stamp" };
        let code = if std::env::var_os(format!("AT_SKIP_{tag}")).is_some() { 5u32 } else {
            crate::at_bridge::at_catalogue_verify''')
        body=body.replace(end,end[:-1]+''' };
        let code = if std::env::var_os(format!("AT_REPLACE_{tag}")).is_some() { 5u32 } else { code };''')
    first=body.index("pub(super) fn declared(")
    helpers=body[:first]
    for signature,args in [
        ("pub(super) fn declared(","name"),("fn reads(","publishes, declared, resource"),
        ("fn tier_prebuilt(","simulator"),("fn private_prebuilt(","directory"),
        ("fn verify(","directory, simulator, expected"),("pub(super) fn read(","simulator"),
        ("pub(crate) fn prepare(","simulator")
    ]:
        start=source.index(signature)
        end=source.index("\n}",start)+2
        at=body.index(signature,first)
        current=body[at:body.index("\n}",at)+2]
        name=signature.split("fn ")[1][:-1]
        if probes and name!="prepare":
            stock=source[start:end].replace("fn "+name+"(","fn at_stock_"+name+"(",1)
            linked=current.replace("fn "+name+"(","fn at_linked_"+name+"(",1)
            header=current[:current.index("{")]
            current=stock+"\n"+linked+"\n"+header+f'''{{
    let answer=at_linked_{name}({args});
    if std::env::var_os("AT_RETURN_RUST_{name}").is_some() {{
        return at_stock_{name}({args});
    }}
    answer
}}'''
        source=source[:start]+current+source[end:]
    return source+"\n"+helpers
