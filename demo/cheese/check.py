"""Enumerate all admissible deliveries on a bounded shop counter."""
from itertools import product


def discrepancies(bound, accepts):
    for order, stock, delivered in product(range(bound + 1), repeat=3):
        expected = min(order, stock)
        if accepts(order, stock, delivered) != (delivered == expected):
            yield order, stock, delivered, expected


def stock_limit(order, stock, delivered):
    return delivered <= stock


def exact_delivery(order, stock, delivered):
    return delivered <= order and delivered <= stock and delivered in (order, stock)


if __name__ == "__main__":
    for rule in (stock_limit, exact_delivery):
        errors = list(discrepancies(5, rule))
        print(f"{rule.__name__}: {len(errors)} disagreements in 216 triples")
    print("Counterexample (order, stock, delivery, required):", (3, 5, 0, min(3, 5)))
