from collections import deque
queue = deque(range(200000))
total = 0
while queue:
    n = queue.popleft()
    total += n
    if n % 3 == 0 and n:
        queue.append(n // 3)
print(total)
