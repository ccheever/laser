# Compare the complete pinned digest with the stream at its actual Hasher.
example=game/"clips/examples"
table=game/"clips/tests/common/table.rs"
indexed=example/"indexed_run.rs"
copies=[]
for module,path in [("table",table),("fixture",game/"clips/tests/common/indexed.rs"),("run",indexed)]:
    copies.append('#[path = '+json.dumps(str(path))+'] mod '+module+';')
s=table.read_text().replace('../../examples/indexed_run.rs',str(indexed))
s=s[s.index("use exact_game_clips::"):].replace("use exact_game_core::data::Hasher;","use super::run as indexed_run;")
s=s.replace("pub fn digest() -> u64","pub fn stream() -> Vec<u8>").replace("Hasher::new()","Vec::new()")
s=s.replace("hash.u64(x.to_bits() as u64)","hash.extend((x.to_bits() as u64).to_le_bytes())")
s=s.replace("hash.u64(indexed_run::run(12, 1, 1));","hash.extend(indexed_run::run(12, 1, 1).to_le_bytes());").replace("hash.finish()","hash")
copies.append('mod sampled {\n'+s+'\n}')
s=indexed.read_text()
s=s[s.index("use exact_game_asset"):s.index("fn main()")].replace("../tests/fixtures/indexed.hex",str(game/"clips/tests/fixtures/indexed.hex"))
s=s.replace("pub fn run(","pub fn trace(log:&mut Vec<u8>,")
s=s.replace("            for pose in &poses {","""            log.extend(entries[0].position.to_le_bytes());
            for pose in &poses {
                log.extend(pose.rotation.z.to_bits().to_le_bytes());""")
copies.append("mod observed {\n"+s+"\n}")
(out/"example.rs").write_text("\n".join(copies))
os.environ["EXAMPLE_SOURCE"]=str(out/"example.rs")
