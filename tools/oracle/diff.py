"""Compare khmer-rs with the reference on a text file, one case per line.

Usage: uv run --with regex python tools/oracle/diff.py --op normalize --lang km corpus/km.txt
"""
import argparse
import importlib.util
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
DISAGREEMENTS = ROOT / "tests" / "disagreements"

_spec = importlib.util.spec_from_file_location("khnormal", ROOT / "tools/oracle/khnormal.py")
ref = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(ref)


def hexs(s):
    return " ".join(f"{ord(c):04X}" for c in s)


def reference(op, lang, line):
    if op == "normalize":
        return ref.khnormal(line, lang)
    if op == "check":
        out = ref.khtest(line, lang)
        return "ok" if out is None else out
    raise ValueError(op)


def accepted(op, lang):
    path = DISAGREEMENTS / "accepted.jsonl"
    if not path.exists():
        return set()
    cases = (json.loads(l) for l in path.read_text(encoding="utf-8").splitlines() if l.strip())
    return {c["input"] for c in cases if c["op"] == op and c.get("lang", "km") == lang}


def ours(op, lang, lines):
    cmd = ["cargo", "run", "-q", "-p", "khmer", "--release", "--example", "lines", "--", op, "--lang", lang]
    data = "\n".join(lines).encode("utf-8")
    out = subprocess.run(cmd, input=data, capture_output=True, check=True, cwd=ROOT).stdout
    results = out.decode("utf-8").split("\n")
    assert results[-1] == "", "output must end with a newline"
    return results[:-1]


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--op", default="normalize", choices=["normalize", "check"])
    p.add_argument("--lang", default="km", choices=["km", "xhm"])
    p.add_argument("--normalized", action="store_true", help="normalize each line with the reference first")
    p.add_argument("file")
    args = p.parse_args()

    raw = pathlib.Path(args.file).read_bytes().decode("utf-8").split("\n")
    lines = [l for l in raw if l]
    if args.normalized:
        lines = [ref.khnormal(l, args.lang) for l in lines]
    skip = accepted(args.op, args.lang)
    got = ours(args.op, args.lang, lines)
    assert len(got) == len(lines), (len(got), len(lines))

    bad = []
    for line, mine in zip(lines, got):
        if line in skip:
            continue
        want = reference(args.op, args.lang, line)
        if mine != want:
            bad.append((line, want, mine))

    suffix = "-normalized" if args.normalized else ""
    DISAGREEMENTS.mkdir(exist_ok=True)
    tsv = DISAGREEMENTS / f"{args.op}-{args.lang}{suffix}.tsv"
    with tsv.open("w", encoding="utf-8") as f:
        f.write("input\treference\tkhmer-rs\n")
        for line, want, mine in bad:
            f.write(f"{hexs(line)}\t{hexs(want)}\t{hexs(mine)}\n")
    for line, want, mine in bad[:50]:
        print(f"input     {hexs(line)}\nreference {hexs(want)}\nkhmer-rs  {hexs(mine)}\n")
    print(f"{len(bad)} disagreements in {len(lines)} lines ({len(skip)} accepted cases skipped)")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
