# Numbers: Python ints never overflow, and // rounds toward negative infinity.
print(-7 // 2)        # floor division
print(-7 % 2)         # remainder takes the sign of the divisor
print(2 ** 64)        # bigger than any 64-bit integer
print(7 / 2)          # / always gives a float
print(10 / 2)         # ...even when it divides evenly
print(0.1 + 0.2)      # floats are floats in every language
print(int("42") + 1)
