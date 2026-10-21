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
import traceback
from datetime import datetime, timezone


def stamp():
    return datetime.now(timezone.utc).isoformat()


def write_json(path, value):
    Path(path).write_text(json.dumps(value, indent=2, sort_keys=True) + "\n")


def error_details(stage, error):
    return {"stage": stage, "type": type(error).__name__, "message": str(error),
            "traceback": "".join(traceback.format_exception(type(error), error, error.__traceback__))}


def empty_events():
    return {"answer": "", "models": [], "usage": [], "tool_calls": [],
            "declared_tools": [], "errors": [], "unparsed": [], "event_count": 0}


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
            raise ValueError("stream event must be an object")
        kind = event.get("type")
        if kind == "system" and event.get("subtype") == "init":
            offered = event.get("tools", [])
            if not isinstance(offered, list):
                raise ValueError("init tools must be a list")
            declared_tools.extend(offered)
        message = event.get("message", event)
        usage_sources = (event, message) if isinstance(message, dict) and message is not event else (event,)
        for source in usage_sources:
            reported_usage = source.get("usage")
            if reported_usage is not None:
                if not isinstance(reported_usage, dict):
                    raise ValueError("usage must be an object or null")
                for field in ("output_tokens", "input_tokens", "cache_read_input_tokens", "cache_creation_input_tokens"):
                    if field in reported_usage and (type(reported_usage[field]) is not int or reported_usage[field] < 0):
                        raise ValueError("usage." + field + " must be a nonnegative integer, excluding bool")
                usage.append(reported_usage)
        if not isinstance(message, dict):
            continue
        if message.get("model"):
            if not isinstance(message["model"], str):
                raise ValueError("model must be a string")
            models.append(message["model"])
        if kind == "assistant" or message.get("role") == "assistant":
            content = message.get("content", [])
            if not isinstance(content, list):
                raise ValueError("assistant content must be a list")
            for block in content:
                if not isinstance(block, dict):
                    raise ValueError("assistant content block must be an object")
                if block.get("type") == "text":
                    if not isinstance(block.get("text", ""), str):
                        raise ValueError("assistant text must be a string")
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


def stop_owned(proc, receipt):
    # Popen(start_new_session=True) makes this recorded child its group leader.
    # Never infer a group from a name, a process search, or a later getpgid race.
    if receipt.get("pid") != proc.pid or receipt.get("pgid") != proc.pid:
        raise ValueError("refusing cleanup without the recorded owned process group")
    def send(sig):
        attempt = {"pid": proc.pid, "pgid": proc.pid, "signal": int(sig)}
        receipt.setdefault("cleanup_signals", []).append(attempt)
        try:
            os.killpg(receipt["pgid"], sig)
            attempt["outcome"] = "sent"
        except ProcessLookupError:
            attempt["outcome"] = "group_not_found"
        except OSError as error:
            attempt["outcome"] = "signal_error"
            attempt["error"] = str(error)
            raise
    send(signal.SIGTERM)
    try:
        proc.wait(timeout=3)
    except subprocess.TimeoutExpired:
        receipt["cleanup_parent_term_timeout"] = True
    finally:
        # Reaping the leader says nothing about descendants that ignored TERM.
        # Always signal the residual recorded group, even after an early exit.
        send(signal.SIGKILL)
    proc.wait(timeout=3)
    receipt["cleanup_leader_exit_code"] = proc.returncode


def call(provider, prompt, destination, timeout=180, effort="low", system=None):
    destination = Path(destination).resolve()
    system = system or ("Solve the supplied task using only the supplied information. "
                        "Do not use tools. Return only the requested JSON, without markdown fences.")
    started = time.monotonic()
    receipt = {"provider": provider, "effort": effort, "started_at": stamp(),
               "timeout_seconds": timeout, "system_prompt": system, "status": "starting",
               "harness_errors": []}
    parsed, proc, created = empty_events(), None, False
    stage = "destination_setup"
    try:
        destination.mkdir(parents=True, exist_ok=False)
        created = True
        prompt_path = destination / "prompt.txt"
        prompt_path.write_text(prompt)
        with tempfile.TemporaryDirectory(prefix="fire-learnability-") as workspace:
            stage = "command_setup"
            argv = command(provider, prompt_path, workspace, effort, system)
            receipt.update(argv=argv, cwd=workspace)
            write_json(destination / "receipt.json", receipt)
            with (destination / "events.jsonl").open("w") as out, (destination / "stderr.log").open("w") as err:
                stage = "process_launch"
                try:
                    proc = subprocess.Popen(argv, cwd=workspace, stdin=subprocess.PIPE,
                                            stdout=out, stderr=err, text=True,
                                            start_new_session=True)
                    receipt.update(pid=proc.pid, pgid=proc.pid, status="running")
                    stage = "process_receipt"
                    write_json(destination / "receipt.json", receipt)
                    stage = "process_communicate"
                    try:
                        proc.communicate(prompt if provider == "claude" else "", timeout=timeout)
                        receipt["status"] = "completed" if proc.returncode == 0 else "provider_error"
                    except subprocess.TimeoutExpired:
                        receipt["status"] = "timeout"
                finally:
                    if proc is not None and (proc.poll() is None or receipt["status"] not in ("completed", "provider_error")):
                        try:
                            stop_owned(proc, receipt)
                        except Exception as error:
                            receipt["harness_errors"].append(error_details("process_cleanup", error))
                            receipt["status"] = "harness_error"
        stage = "event_parse"
        parsed = parse_events((destination / "events.jsonl").read_text())
        if parsed["unparsed"]:
            raise ValueError("provider stdout contains non-JSON stream lines")
        if parsed["errors"] and receipt["status"] == "completed":
            receipt["status"] = "provider_error"
        if parsed["tool_calls"] or parsed["declared_tools"]:
            receipt["status"] = "protocol_violation"
        stage = "answer_write"
        (destination / "answer.txt").write_text(parsed["answer"])
    except Exception as error:
        receipt["harness_errors"].append(error_details(stage, error))
        receipt["status"] = "harness_error"
    finally:
        if receipt["harness_errors"]:
            receipt["status"] = "harness_error"
        receipt.update(elapsed_seconds=time.monotonic() - started, finished_at=stamp(),
                       exit_code=proc.returncode if proc is not None else None,
                       parsed={key: value for key, value in parsed.items() if key != "answer"})
        if created:
            try:
                write_json(destination / "receipt.json", receipt)
            except Exception as error:
                receipt["harness_errors"].append(error_details("receipt_finalize", error))
                receipt["status"] = "harness_error"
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
