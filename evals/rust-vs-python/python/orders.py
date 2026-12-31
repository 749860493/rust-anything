import json
import sys

with open(sys.argv[1]) as orders:
    for line in orders:
        order = json.loads(line)
        order["total"] = sum(item["cents"] * item["count"] for item in order["items"])
        if order["total"] >= 10000:
            sys.stdout.write(json.dumps(order, separators=(",", ":")) + "\n")
