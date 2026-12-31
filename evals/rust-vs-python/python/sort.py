import sys

with open(sys.argv[1]) as names:
    lines = names.read().splitlines()
lines.sort()
sys.stdout.write("\n".join(lines) + "\n")
