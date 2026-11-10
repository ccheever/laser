"""Build and run the pinned real-model callback, retaining argv and uptime."""
import json
import os
from paths2 import B1, CAPTURE, HERE, RESULTS, STAGE, locked, run


def main():
    CAPTURE.mkdir(parents=True, exist_ok=True)
    old = json.loads((HERE/'results/real-inputs.json').read_text())
    prompt = CAPTURE/'prompt.txt'
    prompt.write_text(old['prompt_text'])
    lib = B1/'llama-build/bin'
    # Runtime Metal compilation has no filesystem include search path here.
    # Expand only these two local includes, retaining the pinned shader body.
    metal = STAGE/'llama.cpp/ggml/src/ggml-metal'
    source = (metal/'ggml-metal.metal').read_text()
    source = source.replace('#include "ggml-common.h"',
                            (metal.parent/'ggml-common.h').read_text())
    source = source.replace('#include "ggml-metal-impl.h"',
                            (metal/'ggml-metal-impl.h').read_text())
    (lib/'ggml-metal.metal').write_text(source)
    argv = ['xcrun', 'clang++', '-std=c++17', '-O3',
            '-I'+str(STAGE/'llama.cpp/include'), '-I'+str(STAGE/'llama.cpp/ggml/include'),
            HERE/'model_capture.cpp', '-L'+str(lib), '-Wl,-rpath,'+str(lib),
            '-lllama', '-lggml-base', '-o', B1/'model-capture']
    run(argv, RESULTS/'capture-build.log')
    env = dict(os.environ, GGML_METAL_PATH_RESOURCES=str(lib))
    with locked(RESULTS/'capture-lock.json'):
        run([B1/'model-capture', STAGE/'models/gguf/Llama-3.2-1B-Instruct-Q4_0.gguf',
             prompt, CAPTURE], RESULTS/'capture.log', env=env)


if __name__ == '__main__':
    main()
