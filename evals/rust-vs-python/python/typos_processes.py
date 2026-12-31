import sys
from concurrent.futures import ProcessPoolExecutor
from functools import partial
from os import cpu_count


def distance(a, b):
    row = list(range(len(b) + 1))
    for i, x in enumerate(a):
        corner, row[0] = i, i + 1
        for j, y in enumerate(b, 1):
            corner, row[j] = row[j], min(corner + (x != y), row[j - 1] + 1, row[j] + 1)
    return row[-1]


def closest(words, typo):
    return min(words, key=lambda word: distance(typo, word))


if __name__ == "__main__":
    words = open(sys.argv[1]).read().split()
    typos = open(sys.argv[2]).read().split()
    with ProcessPoolExecutor(cpu_count()) as pool:
        for typo, word in zip(typos, pool.map(partial(closest, words), typos)):
            print(typo, word)
