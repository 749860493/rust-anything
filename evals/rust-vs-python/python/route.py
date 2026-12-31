import sys
from heapq import heappop, heappush

grid = [[int(digit) for digit in line] for line in open(sys.argv[1]).read().split()]
height, width = len(grid), len(grid[0])
best = [[None] * width for _ in range(height)]
queue = [(0, 0, 0)]
while queue:
    cost, y, x = heappop(queue)
    if best[y][x] is not None:
        continue
    best[y][x] = cost
    for ny, nx in ((y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)):
        if 0 <= ny < height and 0 <= nx < width and best[ny][nx] is None:
            heappush(queue, (cost + grid[ny][nx], ny, nx))
print(best[-1][-1])
