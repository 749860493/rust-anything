import hashlib

data = bytes(range(256)) * 4000000
print(hashlib.sha256(data).hexdigest())
