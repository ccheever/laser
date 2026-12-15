import json, pathlib, sys
root=pathlib.Path(sys.argv[1])
artifacts=map(json.loads,(root/(sys.argv[2]+".jsonl")).read_text().splitlines())
lib,=[f for item in artifacts if item.get("reason")=="compiler-artifact"
      and item["target"]["name"]=="exact_markdown" for f in item["filenames"] if f.endswith(".rlib")]
if not pathlib.Path(lib).is_file(): raise SystemExit("missing reference artifact")
(root/sys.argv[2]).write_text(lib)
