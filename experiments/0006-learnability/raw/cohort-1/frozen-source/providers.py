"""Text-only, fresh-process model calls with preserved receipts.

@ref LLP 0006.040#first-study-and-success-conditions — unchanged-model pilot.
"""

import json
import os
from pathlib import Path
import signal
import subprocess
import tempfile
import time
from datetime import datetime, timezone


def stamp():
    return datetime.now(timezone.utc).isoformat()


def write_json(path, value):
    Path(path).write_text(json.dumps(value, indent=2, sort_keys=True) + "\n")


def command(provider, prompt_path, workspace, effort, system):
    if provider == "claude":
        return ["claude", "-p", "--model", "claude-fable-5-1", "--effort", effort,
                "--tools", "", "--safe-mode", "--setting-sources", "",
                "--strict-mcp-config", "--mcp-config", '{"mcpServers":{}}',
                "--disable-slash-commands", "--no-chrome", "--no-session-persistence",
                "--permission-mode", "dontAsk", "--system-prompt", system,
                "--output-format", "stream-json", "--verbose"]
    if provider == "grok":
        # The installed CLI treats --tools "" as its default set, not no tools.
        # The readiness receipt must confirm this explicit deny list empties it.
        disabled = ("run_terminal_command,read_file,search_replace,list_dir,grep,"
                    "kill_command_or_subagent,todo_write,get_command_or_subagent_output,"
                    "scheduler_create,scheduler_delete,scheduler_list,monitor,search_tool,"
                    "use_tool,workflow,enter_plan_mode,exit_plan_mode,ask_user_question,"
                    "send_feedback,image_gen,image_edit,image_to_video,reference_to_video,write")
        return ["grok", "--prompt-file", str(prompt_path), "--model", "grok-4.7",
                "--reasoning-effort", effort, "--tools", "", "--no-subagents",
                "--disallowed-tools", disabled,
                "--disable-web-search", "--max-turns", "1", "--permission-mode",
                "dontAsk", "--cwd", workspace, "--system-prompt-override", system,
                "--verbatim", "--output-format", "streaming-messages-json"]
    raise ValueError("unknown provider: " + provider)


def parse_events(raw):
    events = []
    unparsed = []
    for line in raw.splitlines():
        try:
            events.append(json.loads(line))
        except ValueError:
            unparsed.append(line)
    answer = ""
    texts = []
    tools = []
    models = []
    usage = []
    errors = []
    declared_tools = []
    for event in events:
        if not isinstance(event, dict):
            continue
        kind = event.get("type")
        if kind == "system" and event.get("subtype") == "init":
            declared_tools.extend(event.get("tools", []))
        message = event.get("message", event)
        if not isinstance(message, dict):
            continue
        if message.get("model"):
            models.append(message["model"])
        if message.get("usage"):
            usage.append(message["usage"])
        if kind == "assistant" or message.get("role") == "assistant":
            for block in message.get("content", []):
                if block.get("type") == "text":
                    texts.append(block.get("text", ""))
                elif block.get("type") in ("tool_use", "server_tool_use"):
                    tools.append(block)
        if kind == "result":
            if isinstance(event.get("result"), str):
                answer = event["result"]
            if event.get("is_error"):
                errors.append(event)
        if kind == "error":
            errors.append(event)
    return {"answer": answer or "".join(texts), "models": sorted(set(models)),
            "usage": usage, "tool_calls": tools, "declared_tools": declared_tools,
            "errors": errors, "unparsed": unparsed, "event_count": len(events)}


def call(provider, prompt, destination, timeout=180, effort="low", system=None):
    destination = Path(destination).resolve()
    destination.mkdir(parents=True, exist_ok=False)
    prompt_path = destination / "prompt.txt"
    prompt_path.write_text(prompt)
    system = system or ("Solve the supplied task using only the supplied information. "
                        "Do not use tools. Return only the requested JSON, without markdown fences.")
    started = time.monotonic()
    receipt = {"provider": provider, "effort": effort, "started_at": stamp(),
               "timeout_seconds": timeout, "system_prompt": system, "status": "starting"}
    with tempfile.TemporaryDirectory(prefix="fire-learnability-") as workspace:
        argv = command(provider, prompt_path, workspace, effort, system)
        receipt["argv"] = argv
        receipt["cwd"] = workspace
        with (destination / "events.jsonl").open("w") as out:
            with (destination / "stderr.log").open("w") as err:
                proc = subprocess.Popen(argv, cwd=workspace, stdin=subprocess.PIPE,
                                        stdout=out, stderr=err, text=True,
                                        start_new_session=True)
                receipt.update(pid=proc.pid, pgid=os.getpgid(proc.pid), status="running")
                write_json(destination / "receipt.json", receipt)
                try:
                    proc.communicate(prompt if provider == "claude" else "", timeout=timeout)
                    receipt["status"] = "completed" if proc.returncode == 0 else "provider_error"
                except subprocess.TimeoutExpired:
                    receipt["status"] = "timeout"
                    try:
                        os.killpg(receipt["pgid"], signal.SIGTERM)
                    except ProcessLookupError:
                        pass
                    try:
                        proc.wait(timeout=3)
                    except subprocess.TimeoutExpired:
                        try:
                            os.killpg(receipt["pgid"], signal.SIGKILL)
                        except ProcessLookupError:
                            pass
                        proc.wait(timeout=3)
                receipt["exit_code"] = proc.returncode
    receipt.update(elapsed_seconds=time.monotonic() - started, finished_at=stamp())
    parsed = parse_events((destination / "events.jsonl").read_text())
    if parsed["errors"] and receipt["status"] == "completed":
        receipt["status"] = "provider_error"
    if parsed["tool_calls"] or parsed["declared_tools"]:
        receipt["status"] = "protocol_violation"
    receipt["parsed"] = {key: value for key, value in parsed.items() if key != "answer"}
    (destination / "answer.txt").write_text(parsed["answer"])
    write_json(destination / "receipt.json", receipt)
    return dict(receipt, answer=parsed["answer"])


def preflight(root):
    from concurrent.futures import ThreadPoolExecutor
    root = Path(root)
    prompt = 'Reply with exactly this JSON: {"ready":true}'
    with ThreadPoolExecutor(max_workers=2) as pool:
        jobs = {name: pool.submit(call, name, prompt, root / name, 90)
                for name in ("claude", "grok")}
        for name, job in jobs.items():
            result = job.result()
            print(json.dumps({"provider": name, "status": result["status"],
                              "elapsed": result["elapsed_seconds"], "answer": result["answer"],
                              "parsed": result["parsed"]}), flush=True)


if __name__ == "__main__":
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("preflight_directory", type=Path)
    preflight(parser.parse_args().preflight_directory)
