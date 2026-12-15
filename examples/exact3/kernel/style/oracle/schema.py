"""Generator comparisons run before compiling either workspace's tests."""
from pathlib import Path
import shutil


def prepare_generator(workspace):
    package = workspace/"kernel/style"
    examples = package/"examples"
    examples.mkdir(exist_ok=True)
    shutil.copy("oracle/adapter/schema_input.rs",examples/"schema_input.inc")
    shutil.copy("oracle/adapter/codec_tag.rs",examples/"codec_tag.inc")
    shutil.copy("oracle/adapter/default_input.rs",examples/"default_input.inc")
    shutil.copy("oracle/adapter/storage_input.rs",examples/"storage_input.inc")
    shutil.copy("oracle/generator.rs",examples)
    with (package/"Cargo.toml").open("a") as f:
        f.write('\n[dev-dependencies]\nserde = { version = "1.0", features = ["derive"] }\nserde_json = "1.0"\n')


def generator_vectors(name,rows):
    case = "validation" if name=="validate" else name
    size = {"codec":64,"defaults":16,"storage":3}.get(name,8)
    text = Path("oracle/"+name+".lsrk").read_text()
    for start in range(0,len(rows),size):
        data = "".join("\\x%02x"%b for b in b"".join(rows[start:start+size]))
        text+=f'\n@export_abi\nfn test_ks_{case}_{start}() -> bool:\n\tfacets no_gc, fuel\n\treturn ks_replay_{case}(b"{data}")\n'
    return text


def provider():
    schema = Path("vendor/kernel/schema")
    common = (schema/"common.lsrk").read_text()
    vocab = (schema/"vocabulary.lsrk").read_text()
    labels = (schema/"build/schema_types.lsrk").read_text().split("@export_abi")[0]
    return labels+common[:common.index("fn sc_lower")]+vocab[vocab.index("const SC_CODECS"):vocab.index("fn sc_codec(")]
