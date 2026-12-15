"""Compare every recorded failure with the lead's unmodified Rust controls."""
import hashlib,json,re,sys
from pathlib import Path

def cases(data):
    return set(re.findall(r'(?m)^---- (\S+) stdout ----$',data))

def sites(data):
    return dict(re.findall(r"(?m)^thread '([^']+)' .*?panicked at ([^\n]+):$",data))

def compare(d):
    result={}
    for key,name in [('dependent','exact-web-routes-check'),('web','exact-static-web')]:
        log=d/(key+'.log')
        if not log.exists(): continue
        path=Path('../oracle/failures/stock-'+name+'.txt')
        candidate,stock=log.read_text(),path.read_text()
        a,b=cases(candidate),cases(stock)
        ours,theirs=sites(candidate),sites(stock)
        result[name]={'reference':str(path),'sha256':hashlib.sha256(path.read_bytes()).hexdigest(),
                      'same_name_and_location':sorted(x for x in a&b if x in ours and ours[x]==theirs.get(x)),
                      'different_location':sorted(x for x in a&b if x not in ours or ours[x]!=theirs.get(x)),
                      'only_adapter':sorted(a-b),'only_control':sorted(b-a)}
    Path('controls.json').write_text(json.dumps(result,indent=2)+'\n')
    return result

if __name__=='__main__':
    for key,val in compare(Path(sys.argv[1])).items():
        print(key,len(val['same_name_and_location']),val['different_location'],val['only_adapter'],val['only_control'])
