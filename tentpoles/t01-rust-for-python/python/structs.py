# Structs: a dataclass with a method and a custom string form.
import math
from dataclasses import dataclass


@dataclass
class Point:
    x: float
    y: float

    def distance(self, other: "Point") -> float:
        return math.hypot(self.x - other.x, self.y - other.y)

    def __str__(self) -> str:
        return f"({self.x}, {self.y})"


a = Point(0.0, 0.0)
b = Point(3.0, 4.0)
print(a)
print(b)
print(a.distance(b))
