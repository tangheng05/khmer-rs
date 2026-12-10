"""Download Khmer Wikipedia and write up to 200,000 unique Khmer lines to corpus/km.txt.

The corpus is CC BY-SA and used for testing only; it stays out of git.
"""
import bz2
import html
import pathlib
import re
import urllib.request

URL = "https://dumps.wikimedia.org/kmwiki/latest/kmwiki-latest-pages-articles.xml.bz2"
OUT = pathlib.Path(__file__).resolve().parents[2] / "corpus" / "km.txt"
LIMIT = 200_000
KHMER = re.compile("[ក-៿]")
TAG = re.compile(r"<[^>]*>")


def lines(stream):
    dec = bz2.BZ2Decompressor()
    rest = b""
    while chunk := stream.read(1 << 20):
        data = rest + dec.decompress(chunk)
        *done, rest = data.split(b"\n")
        for raw in done:
            yield raw.decode("utf-8", "replace")
        if dec.eof:
            break
    if rest:
        yield rest.decode("utf-8", "replace")


def main():
    OUT.parent.mkdir(exist_ok=True)
    seen = set()
    req = urllib.request.Request(URL, headers={"User-Agent": "khmer-rs-corpus/0.1"})
    with urllib.request.urlopen(req) as resp, OUT.open("w", encoding="utf-8") as out:
        for line in lines(resp):
            text = TAG.sub("", html.unescape(TAG.sub("", line))).strip()
            if not KHMER.search(text) or text in seen:
                continue
            seen.add(text)
            out.write(text + "\n")
            if len(seen) >= LIMIT:
                break
    print(f"{len(seen)} lines -> {OUT}")


if __name__ == "__main__":
    main()
