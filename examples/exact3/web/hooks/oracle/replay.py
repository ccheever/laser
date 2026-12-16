from pathlib import Path

home=Path(__file__).resolve().parent

def wasm_inputs(directory):
    # Avoid modifying the shared baseline when a writer gains a private corpus.
    folder=directory/'oracle'
    folder.mkdir(exist_ok=True,parents=True)
    (folder/'vectors.tsv').write_bytes((home/'vectors.tsv').read_bytes()+(home/'adoption.tsv').read_bytes())
    (folder/'observed.tsv').write_bytes((home/'observed.tsv').read_bytes())
    return directory
