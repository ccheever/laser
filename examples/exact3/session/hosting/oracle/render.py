from pathlib import Path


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
    return src
