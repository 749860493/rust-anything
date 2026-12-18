import json

import textkit

calls = [json.loads(line) for line in open("examples.jsonl", encoding="utf-8") if line.strip()]
for _ in range(400):
    for c in calls:
        try:
            getattr(textkit, c["fn"])(*c["args"])
        except Exception:
            pass
