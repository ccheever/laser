"""Fetch immutable public model revisions; weights stay outside git."""
import hashlib
import json
from pathlib import Path
import urllib.request

SOURCE = Path(__file__).resolve().parent / 'results'
DEST = Path.home() / 'projects/laser-lanes/_src/b0/models'


def main():
    records = []
    for arm in ('gguf', 'mlx'):
        meta = json.loads((SOURCE / (arm + '-source.json')).read_text())
        directory = DEST / arm
        directory.mkdir(parents=True, exist_ok=True)
        for item in meta['siblings']:
            name = item['rfilename']
            wanted = (name.endswith('Q4_0.gguf') if arm == 'gguf' else
                      name.endswith(('.safetensors', '.json')))
            if not wanted and name not in ('README.md', 'LICENSE', 'LICENSE.txt', 'USE_POLICY.md'):
                continue
            url = 'https://huggingface.co/' + meta['id'] + '/resolve/' + meta['sha'] + '/' + name
            path = directory / name
            if not path.exists():
                print('fetch', url, flush=True)
                urllib.request.urlretrieve(url, path)
            digest = hashlib.sha256()
            with path.open('rb') as stream:
                for chunk in iter(lambda: stream.read(8 * 1024 * 1024), b''):
                    digest.update(chunk)
            sha = digest.hexdigest()
            expected = item.get('lfs', {}).get('sha256')
            if expected and sha != expected:
                raise RuntimeError('LFS digest mismatch: ' + name)
            records.append(dict(arm=arm, source=url, revision=meta['sha'],
                                path=str(path), bytes=path.stat().st_size, sha256=sha,
                                lfs_verified=bool(expected), license=meta.get('cardData', {}).get('license')))
            (SOURCE / 'weights.json').write_text(json.dumps(records, indent=2) + '\n')
            print(name, path.stat().st_size, sha, flush=True)


if __name__ == '__main__':
    main()
