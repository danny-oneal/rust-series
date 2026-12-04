# Numbers: Python ints never overflow, and // rounds toward negative infinity.
# Careful in Rust: / and % truncate toward zero, and i64::div_euclid / rem_euclid
# match Python's // and % only when the divisor is positive (7 // -2 is -4 in
# Python, but 7i64.div_euclid(-2) is -3).
print(-7 // 2)        # floor division
print(-7 % 2)         # Python's % takes the sign of the divisor
print(2 ** 64)        # bigger than any 64-bit integer
print(7 / 2)          # / always gives a float
print(10 / 2)         # ...even when it divides evenly
print(0.1 + 0.2)      # floats are floats in every language
print(int("42") + 1)
