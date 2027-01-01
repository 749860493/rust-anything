counts = {}
x = 1
for _ in range(5000000):
    x = (x * 1103515245 + 12345) % 2147483648
    key = x % 1000003
    counts[key] = counts.get(key, 0) + 1
print(len(counts), max(counts.values()))
