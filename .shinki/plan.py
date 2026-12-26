"""Derive CI and release sets from the producer's supported triples."""
import argparse
import json
from pathlib import Path
import runpy


def runner(target):
    if target.endswith("-windows-msvc"):
        return "windows-2022"
    if "-apple-" in target:
        return "macos-15-intel" if target.startswith("x86_64") else "macos-15"
    return "ubuntu-24.04"


def plan(event):
    targets = runpy.run_path(str(Path(__file__).with_name("core-ci.py")))["TARGETS"]
    if event == "release":
        return [target for target, mode in targets.items() if mode == "standalone"]
    return [
        dict(target=target, runner=runner(target), mode=mode)
        for target, mode in targets.items()
        if event != "pull_request" or target == "x86_64-unknown-linux-gnu"
    ]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("event", choices=["release", "workflow_dispatch", "pull_request"])
    print(json.dumps(plan(parser.parse_args().event), separators=(",", ":")))
