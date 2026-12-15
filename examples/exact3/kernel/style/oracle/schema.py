"""Generator comparisons run before compiling either workspace's tests."""
from pathlib import Path
import shutil


def prepare_generator(workspace):
    package = workspace/"kernel/style"
    examples = package/"examples"
    examples.mkdir(exist_ok=True)
    shutil.copy("oracle/adapter/schema_input.rs",examples/"schema_input.inc")
    shutil.copy("oracle/generator.rs",examples)
    with (package/"Cargo.toml").open("a") as f:
        f.write('\n[dev-dependencies]\nserde = { version = "1.0", features = ["derive"] }\nserde_json = "1.0"\n')


def validation_vectors(rows):
    text = Path("oracle/validate.lsrk").read_text()
    for start in range(0,len(rows),8):
        data = "".join("\\x%02x"%b for b in b"".join(rows[start:start+8]))
        text+=f'\n@export_abi\nfn test_ks_validation_{start}() -> bool:\n\tfacets no_gc, fuel\n\treturn ks_replay_validation(b"{data}")\n'
    return text


def provider():
    schema = Path("vendor/kernel/schema")
    common = (schema/"common.lsrk").read_text()
    vocab = (schema/"vocabulary.lsrk").read_text()
    return common[:common.index("fn sc_lower")]+vocab[vocab.index("const SC_CODECS"):vocab.index("fn sc_codec(")]
