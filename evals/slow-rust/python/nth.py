text = "the quick brown fox jumps over the lazy dog " * 2000
count = 0
for i in range(len(text) - 1):
    if text[i] == "o" and text[i + 1] == "v":
        count += 1
print(count)
