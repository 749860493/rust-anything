import csv
import sys
from dataclasses import dataclass


@dataclass(slots=True)
class Sale:
    id: int
    day: str
    country: str
    product: str
    amount: float


with open(sys.argv[1], newline="") as file:
    rows = csv.reader(file)
    next(rows)
    sales = [Sale(int(id), day, country, product, float(amount)) for id, day, country, product, amount in rows]
sales.sort(key=lambda sale: (-sale.amount, sale.id))
for sale in sales[:20]:
    print(sale.id, sale.day, sale.country, sale.product, f"{sale.amount:.2f}")
