"""Lend the rows of the existing Rust index without cloning their payloads."""
from pathlib import Path
import re


def install(game, here):
    # Preserve the original index layout, including holes, free chain and
    # search counters. The only replaced expression copies the occupied rows.
    path = game / "store/src/indexed.rs"
    text = path.read_text()
    start = text.index("impl<K: Ord + Clone, V: Clone> Clone for Indexed<K, V>")
    end = text.index("\n}",start) + 2
    method = text[start:end]
    assert method.count("values: self.values.clone(),") == 1
    method = method.replace("V: Clone> Clone for Indexed", "V> Indexed")
    method = method.replace("fn clone(&self)", "pub fn views_map(&self, mut convert: impl FnMut(usize,&V) -> V)")
    method = method.replace("values: self.values.clone(),",
        "values: self.values.iter().enumerate().map(|(i,row)| row.as_ref().map(|v| convert(i,v))).collect(),")
    path.write_text(text+"\n"+method+"""
impl<K: Ord + Clone, V> Indexed<K,V> {
    pub fn views_capacity(&self) -> usize { self.values.len() }
    pub fn views_keys(&self) -> impl Iterator<Item=(&K,usize)> {
        self.index.iter().map(|(k,i)|(k,*i))
    }
}
""")

    # Project Looks in derive order. Every field except the live or retiring
    # payloads retains its original Clone implementation and cfg conditions.
    path = game / "core/src/looks.rs"
    text = path.read_text()
    fields = text.split("pub struct Looks {",1)[1].split("\n}",1)[0].splitlines()
    body = []
    for line in fields:
        if not line.strip() or line.strip().startswith("//"):
            continue
        if line.strip().startswith("#"):
            body.append(line)
            continue
        name = re.fullmatch(r"    (?:pub\(crate\) )?(\w+): .+,",line)[1]
        expr = "self."+name+".clone()"
        if name == "rows":
            expr = "self.rows.views_map(|i,row| claims.row(Some(i),row))"
        if name == "retired":
            expr = "self.retired.iter().map(|row| claims.row(None,row)).collect()"
        body.append("            "+name+": "+expr+",")
    method = """
impl Looks {
    pub(crate) fn views_snapshot(&self) -> (Self, ViewsProofClaims) {
        let mut claims = ViewsProofClaims::new(self.rows.views_capacity());
        for (key,i) in self.rows.views_keys() {
            claims.live.at_mut(i)[3]=key.1;
        }
        let projection = Self {
""" + "\n".join(body) + """
        };
        (projection, claims)
    }
}
"""
    path.write_text(text+"\n"+(here / "snapshot.rs").read_text()+method)

    path = game / "core/src/present.rs"
    text = path.read_text()
    fields = text.split("pub(crate) struct Scopes {",1)[1].split("\n}",1)[0].splitlines()
    bank = set("epoch since reset tick stale unfinished sequence_published outside outside_staging settings faults".split())
    body = []
    for line in fields:
        if not line.strip() or line.strip().startswith("//"):
            continue
        if line.strip().startswith("#"):
            body.append(line)
            continue
        name = re.fullmatch(r"    (?:pub(?:\(crate\))? )?(\w+): .+,",line)[1]
        expr = "Default::default()" if name in bank else f"self.{name}.clone()"
        if name == "groups":
            expr = "self.groups.iter().map(|g|views_group(g,&mut words,&mut turns)).collect()"
        body.append("            "+name+": "+expr+",")
    path.write_text(text+"\n"+(here/"scopes.rs").read_text().replace("            // PROJECTION","\n".join(body)))
