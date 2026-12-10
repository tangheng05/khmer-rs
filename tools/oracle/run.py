"""Run the reference on golden-format JSONL from stdin; print {"output": ...} per line."""
import importlib.util
import json
import pathlib
import sys

_spec = importlib.util.spec_from_file_location(
    "khnormal", pathlib.Path(__file__).with_name("khnormal.py")
)
khnormal = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(khnormal)


def run(case):
    lang = case.get("lang", "km")
    if case["op"] == "normalize":
        return khnormal.khnormal(case["input"], lang)
    if case["op"] == "check":
        return khnormal.khtest(case["input"], lang)
    raise ValueError(f"no reference for op {case['op']!r}")


def main():
    mismatches = 0
    for line in sys.stdin:
        if not line.strip():
            continue
        case = json.loads(line)
        out = run(case)
        if "expected" in case and out != case["expected"]:
            mismatches += 1
        print(json.dumps({"output": out}, ensure_ascii=False))
    print(f"{mismatches} mismatches", file=sys.stderr)


if __name__ == "__main__":
    main()
