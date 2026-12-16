from pathlib import Path
import runpy


def replay():
    src = Path("oracle/replay.lsrk").read_text()
    for row in Path("oracle/candidate.tsv").read_text().splitlines():
        fault, trace, answer = row.split("\t")
        src += f"\n@export_abi\npub fn test_ses_host_candidate_{fault}() -> bool:\n"
        src += f'\tif not ses_host_trace(fault: {fault}, trace: b"{trace}", cancel_at: 0): return false\n'
        mode, value = (2, "Ok(Closed)") if fault == "6" else (1, answer)
        if answer == "ok":
            mode, value, answer = 0, "", "replay-"
        src += f'\treturn ses_host_text_check(mode: {mode}, value: b"{value}", expected: b"{answer}")\n'
    return src+"\n"+Path("oracle/hosts.lsrk").read_text()+"\n"+journal()+"\n"+Path("oracle/operations.lsrk").read_text()+"\n"+Path("oracle/names.lsrk").read_text()+"\n"+live()+"\n"+Path("oracle/tables.lsrk").read_text()+"\n"+Path("oracle/diagnostics.lsrk").read_text()+"\n"+Path("oracle/paths.lsrk").read_text()


def journal():
    src=Path("oracle/journal.lsrk").read_text()
    for i,row in enumerate(Path("oracle/journal.tsv").read_text().splitlines()):
        kind,*f=row.split()
        checks=[]
        if kind=="admit":
            tag,verb,answer,v,admits,edit,status=f
            checks.append(f"ses_host_admits(tag: {tag},verb: {verb},answer: {answer},verdict: {v},opened: false)=={admits}")
            checks.append(f"ses_host_is_edit(tag: {tag},verb: {verb})=={edit}")
            checks.append(f"ses_host_replayed(tag: {tag},expected: 0,disposition: 0,answer: {answer},verdict: {v})=={status}")
        elif kind=="cut":
            first,wanted,blocked=f
            present=str(int(first)!=2**64-1).lower()
            checks.append(f"ses_host_barrier(first: {first},wanted: {wanted},present: {present})=={blocked}")
        elif kind=="event":
            verb,d,answer,v,action=f
            checks.append(f"ses_host_event(tag: 0,verb: {verb},disposition: {d},answer: {answer},verdict: {v},opened: false)=={action}")
        elif kind=="reply":
            d,answer,v,stored=f
            checks.append(f"ses_hosting_reply(disposition: {d},answer: {answer},verdict: {v})=={stored}")
        elif kind=="digest":
            seed,expected,raw=f
            payload="".join(f"\\x{b:02x}" for b in bytes.fromhex(raw[1:]))
            checks.append(f'ses_hosting_digest(seed: {seed},data: b"{payload}")=={expected}')
        else:
            raise ValueError(row)
        src+=f"\n@export_abi\npub fn test_ses_host_{kind}_{i}() -> bool:\n"
        src+="\treturn "+" and ".join(checks)+"\n"
    return src

def live():
    return runpy.run_path("oracle/live.py")["render"](Path("oracle/live.tsv").read_text())
