"""Observe the real llama.cpp model graph with fp16 KV, including embedding and tail."""
from common import *

def main():
    dest=WORK/'capture';dest.mkdir(exist_ok=True)
    prompt=dest/'prompt.txt';prompt.write_text(json.loads((HERE.parent/'results/real-inputs.json').read_text())['prompt_text'])
    env=dict(ENV,GGML_METAL_PATH_RESOURCES=str(B1/'llama-build/bin'))
    with locked(RESULTS/'capture-lock.json'):
        run([WORK/'model',MODEL,prompt,dest,'capture'],'capture.log',env=env)

if __name__=='__main__':main()
