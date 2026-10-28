"""Summarize all retained final epochs; no sample or epoch exclusions."""
import json
from pathlib import Path
import statistics


def summarize(directory):
    result = {}
    for arm in ('unfused', 'fused', 'mlx', 'llama'):
        samples, epochs, counts = [], [], []
        for path in sorted(directory.glob(arm+'-[0-9]*.jsonl')):
            rows = [json.loads(x) for x in path.read_text().splitlines()]
            row = next(r for r in rows if r['kind'] in ('compiler_layer', 'mlx_prefill_layer', 'llama_prefill_layer'))
            samples += row['samples_us']
            epochs.append(row['median_us'])
            counts += row.get('command_buffer_counts', [1]*len(row['samples_us']))
        samples.sort()
        median = statistics.median(samples)
        result[arm] = dict(samples=len(samples), epochs=len(epochs), median_us=median,
            p10_us=samples[len(samples)//10], p90_us=samples[9*len(samples)//10],
            epoch_medians_us=epochs, command_buffers_min=min(counts), command_buffers_max=max(counts),
            derived_stack_us=16*median, derived_prompt_tokens_per_second=512e6/(16*median))
    return result


def main():
    root = Path(__file__).resolve().parent/'results/tc-prefill'
    result = summarize(root/'final')
    result['meaning'] = 'Unofficial, Studio B/shared. 16-layer rates derived as 512e6/(16*median_us); no measured full model.'
    (root/'summary.json').write_text(json.dumps(result, indent=2)+'\n')
    for name, row in result.items():
        if isinstance(row, dict):
            print(f"{name}: {row['median_us']:.2f} us ({row['p10_us']:.2f}–{row['p90_us']:.2f}); derived {row['derived_prompt_tokens_per_second']:.2f} prompt tokens/s")


if __name__ == '__main__':
    main()
