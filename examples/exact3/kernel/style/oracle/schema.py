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
    shutil.copy("oracle/adapter/driver_input.rs",examples/"driver_input.inc")
    driver=(package/"build.rs").read_text()
    (examples/"driver.inc").write_text(driver[driver.index("fn generate("):driver.index("fn main()")])
    shutil.copy("oracle/generator.rs",examples)
    shutil.copy("oracle/errors.rs",examples)
    shutil.copy("oracle/mask_cases.rs",examples)
    shutil.copy("oracle/copy_cases.rs",examples)
    shutil.copy("oracle/block_cases.rs",examples)
    shutil.copy("oracle/diff_cases.rs",examples)
    shutil.copy("oracle/relative_cases.rs",examples)
    shutil.copy("oracle/raw.inc",examples)
    shutil.copyfile("oracle/adapter/error_input.rs",examples/"error_input.inc")
    with (package/"Cargo.toml").open("a") as f:
        f.write('\n[dev-dependencies]\nlibm = "=0.2.16"\nserde = { version = "1.0", features = ["derive"] }\nserde_json = "1.0"\n')


def generator_vectors(name,rows):
    case = "validation" if name=="validate" else name
    size = {"codec":64,"defaults":16,"storage":3,"driver":2,"error":24,"input":3,"masks":40,"transfers":32,"diff":40}.get(name,8)
    text = Path("oracle/"+name+".lsrk").read_text()
    for start in range(0,len(rows),size):
        data = "".join("\\x%02x"%b for b in b"".join(rows[start:start+size]))
        text+=f'\n@export_abi\nfn test_ks_{case}_{start}() -> bool:\n\tfacets no_gc, fuel\n\treturn ks_replay_{case}(b"{data}")\n'
    return text.replace("facets no_gc, fuel","facets fuel") if name in ("input","relative") else text


def provider():
    schema = Path("vendor/kernel/schema")
    common = (schema/"common.lsrk").read_text()
    vocab = (schema/"vocabulary.lsrk").read_text()
    labels = (schema/"build/schema_types.lsrk").read_text().split("@export_abi")[0]
    span=(schema/"types.lsrk").read_text().split("record ScPlaced:")[0]
    safe=(schema/"safe_area.lsrk").read_text().split("@export_abi\nfn test_")[0]
    numbers=(schema/"numbers.lsrk").read_text().split("fn sc_float")[0]
    parser=(schema/"build/json.lsrk").read_text().split("@export_abi\nfn test_")[0]
    return (labels+span+common[:common.index("fn sc_finite")]+numbers+parser+safe+
            vocab[vocab.index("const SC_CODECS"):vocab.index("fn sc_codec(")])
