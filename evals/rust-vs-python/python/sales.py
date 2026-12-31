import csv
import sys

totals = {}
with open(sys.argv[1], newline="") as file:
    rows = csv.reader(file)
    next(rows)
    for id, day, country, product, amount in rows:
        totals[country] = totals.get(country, 0.0) + float(amount)
for country in sorted(totals):
    print(country, f"{totals[country]:.2f}")
