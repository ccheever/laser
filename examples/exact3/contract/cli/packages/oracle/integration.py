"""Run Cargo alongside the differential checks, using the common four-slot gate."""
from pathlib import Path
import json,sys
sys.path.insert(0,str(Path.cwd().parent/'oracle'))
from group_runner import work, evidence, failures, clean
from suites import suites

try:
    suites(sys.argv[1:])
except Exception as error:
    failures.append(clean(str(error)))
    raise
finally:
    evidence['failed_steps']=failures
    (work/'integration.json').write_text(json.dumps(evidence,indent=2)+'\n')
