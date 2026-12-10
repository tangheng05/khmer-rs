# Disagreements with the reference

`tools/oracle/diff.py` writes every case where khmer-rs and the reference (`tools/oracle/khnormal.py`) disagree to `<op>-<lang>.tsv` here, as code-point hex. These files are not committed unless reviewed.

`accepted.jsonl` lists cases where we are sure the reference is wrong (golden-line format). Each needs a write-up under "Upstream questions" in `docs/research.md` and the author's review. `diff.py` skips them.
