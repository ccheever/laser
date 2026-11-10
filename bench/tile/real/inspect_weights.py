"""Read GGUF metadata/tensor inventory through the pinned upstream reader."""
import json
import sys
from pathlib import Path
BASE = Path.home()/'projects/laser-lanes/_src/b0'
sys.path.insert(0,str(BASE/'llama.cpp/gguf-py'))
from gguf import GGUFReader


def main():
    reader=GGUFReader(str(BASE/'models/gguf/Llama-3.2-1B-Instruct-Q4_0.gguf'))
    fields={}
    for key, field in reader.fields.items():
        if key.startswith(('llama.','general.')):
            fields[key]=field.contents()
    tensors=[dict(name=t.name,shape=t.shape.tolist(),type=t.tensor_type.name,bytes=t.n_bytes)
             for t in reader.tensors]
    print(json.dumps(dict(fields=fields,tensors=tensors),indent=2))


if __name__=='__main__':main()
