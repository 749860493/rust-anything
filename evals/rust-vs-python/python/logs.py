import re
import sys

REQUEST = re.compile(r'"(\w+) (\S+) HTTP/[\d.]+" (\d{3}) (\d+)')

errors, sent = {}, {}
with open(sys.argv[1]) as log:
    for line in log:
        method, path, status, size = REQUEST.search(line).groups()
        sent[path] = sent.get(path, 0) + int(size)
        if status >= "500":
            errors[path] = errors.get(path, 0) + 1
for path in sorted(sent):
    print(path, sent[path], errors.get(path, 0))
