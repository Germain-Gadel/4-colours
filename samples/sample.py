# 4 Colours sample: Python

import math
from dataclasses import dataclass


@dataclass
class Point:
    x: float
    y: float

    def distance(self, other: "Point") -> float:
        # `self` should be red; other parameters soft yellow only where declared.
        return math.hypot(self.x - other.x, self.y - other.y)


def describe(value, verbose=False):
    # Word operators (and / or / not / in / is) stay bold red.
    if value is None or not verbose:
        return "nothing"
    if value in (1, 2, 3) and verbose:
        return f"small: {value!r}\n"
    return "%s items" % len(value)


print(describe([1, 2], verbose=True), Point(0, 0).distance(Point(3, 4)))
