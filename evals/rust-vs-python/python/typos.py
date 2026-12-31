import sys


def distance(a, b):
    row = list(range(len(b) + 1))
    for i, x in enumerate(a):
        corner, row[0] = i, i + 1
        for j, y in enumerate(b, 1):
            corner, row[j] = row[j], min(corner + (x != y), row[j - 1] + 1, row[j] + 1)
    return row[-1]


def closest(typo, words):
    return min(words, key=lambda word: distance(typo, word))


words = open(sys.argv[1]).read().split()
for typo in open(sys.argv[2]).read().split():
    print(typo, closest(typo, words))
