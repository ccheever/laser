from pathlib import Path

base=['fields','text','number','radix','pull','json','ignore','digest']
sources=['json_view','surface','publication','reach']
def source(root):
    paths=[root/'vendor/base'/(n+'.lsrk') for n in base]+[root/(n+'.lsrk') for n in sources]
    return ''.join(''.join(('\t'*((len(line)-len(line.lstrip(' ')))//2)+line.lstrip(' ')) for line in p.open() if not line.startswith('from ')).replace('pub record ','record ')+'\n' for p in paths)
if __name__=='__main__':
    print(source(Path.cwd()))
