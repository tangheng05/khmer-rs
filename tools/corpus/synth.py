"""Write seeded random Khmer strings to corpus/synth.txt to stress the rules beyond real text."""
import pathlib
import random

OUT = pathlib.Path(__file__).resolve().parents[2] / "corpus" / "synth.txt"
ALPHABET = [chr(c) for c in range(0x1780, 0x17DE)] + ["្"] * 20 + ["​", "‌", "‍", "a", " "]


def main(n=200_000, seed=61):
    rng = random.Random(seed)
    OUT.parent.mkdir(exist_ok=True)
    with OUT.open("w", encoding="utf-8") as f:
        for _ in range(n):
            f.write("".join(rng.choice(ALPHABET) for _ in range(rng.randint(1, 12))) + "\n")
    print(f"{n} lines -> {OUT}")


if __name__ == "__main__":
    main()
