import re
import sys

pattern = re.compile(r"user=(\d+) took (\d+)ms")
totals = {}
with open(sys.argv[1]) as log:
    for line in log:
        user, ms = pattern.search(line).groups()
        ms = int(ms)
        totals[user] = totals.get(user, 0) + ms
        if ms > 800:
            print("slow:", line.rstrip())
for user, ms in sorted(totals.items()):
    print(user, ms)
