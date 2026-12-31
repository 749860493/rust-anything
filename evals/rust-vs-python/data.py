import json
import random
import sys
from pathlib import Path

SYLLABLES = "ba be bi bo da de di do fa fe fi ga ge go ka ke ki ko la le li lo ma me mi mo na ne ni no pa pe pi po ra re ri ro sa se si so ta te ti to va ve vi vo".split()
COUNTRIES = "AT AU BE BR CA CH DE DK ES FI FR GB GR IE IN IT JP KR MX NL NO PL PT SE TR US".split()
PATHS = ["/", "/cart", "/checkout", "/login", "/search", "/api/items", "/api/orders", "/help", "/static/app.js", "/static/app.css"]
STATUS = [200] * 90 + [301] * 4 + [404] * 4 + [500, 503]


def make(folder):
    folder.mkdir(parents=True, exist_ok=True)
    rng = random.Random(2027)
    pick = lambda items: items[int(rng.random() * len(items))]
    number = lambda low, high: low + int(rng.random() * (high - low + 1))
    word = lambda: "".join(pick(SYLLABLES) for _ in range(number(2, 5)))

    words = sorted({word() for _ in range(5200)})[:5000]
    (folder / "words.txt").write_text("\n".join(words) + "\n")
    typos = []
    for _ in range(100):
        letters = list(pick(words))
        letters[number(0, len(letters) - 1)] = pick("aeiou")
        letters.insert(number(0, len(letters)), pick("lmnr"))
        typos.append("".join(letters))
    (folder / "typos.txt").write_text("\n".join(typos) + "\n")

    (folder / "grid.txt").write_text("".join("".join(str(number(1, 9)) for _ in range(800)) + "\n" for _ in range(800)))

    with open(folder / "text.txt", "w") as out:
        common = [word() for _ in range(300)]
        rare = [word() for _ in range(60000)]
        for _ in range(1500000):
            out.write(" ".join(pick(common) if rng.random() < 0.6 else pick(rare) for _ in range(12)) + "\n")

    with open(folder / "names.txt", "w") as out:
        for _ in range(3000000):
            out.write(f"{word()} {word()}\n")

    with open(folder / "sales.csv", "w") as out:
        out.write("id,day,country,product,amount\n")
        for row in range(2000000):
            out.write(f"{row},2026-{number(1, 12):02}-{number(1, 28):02},{pick(COUNTRIES)},{pick(common)},{number(100, 99999) / 100:.2f}\n")

    with open(folder / "orders.jsonl", "w") as out:
        for row in range(300000):
            items = [{"name": pick(common), "cents": number(100, 9999), "count": number(1, 5)} for _ in range(number(1, 6))]
            order = {"id": row, "customer": f"{word()} {word()}", "country": pick(COUNTRIES), "items": items}
            out.write(json.dumps(order, separators=(",", ":")) + "\n")

    with open(folder / "access.log", "w") as out:
        for _ in range(3000000):
            address = f"203.0.113.{number(1, 254)}"
            clock = f"{number(0, 23):02}:{number(0, 59):02}:{number(0, 59):02}"
            out.write(f'{address} - - [01/Jan/2027:{clock} +0000] "GET {pick(PATHS)} HTTP/1.1" {pick(STATUS)} {number(200, 90000)}\n')

    block = rng.randbytes(1 << 20)
    with open(folder / "backup.bin", "wb") as out:
        for part in range(1024):
            out.write(part.to_bytes(4, "big") + block[4:])


if __name__ == "__main__":
    make(Path(sys.argv[1]))
