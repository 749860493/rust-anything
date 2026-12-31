import sys
from collections import Counter

counts = Counter()
with open(sys.argv[1]) as text:
    for line in text:
        counts.update(line.split())
for word, count in sorted(counts.items(), key=lambda item: (-item[1], item[0]))[:20]:
    print(word, count)
