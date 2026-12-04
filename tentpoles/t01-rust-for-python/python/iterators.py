# Iterators: comprehensions, enumerate and zip.
nums = [1, 2, 3, 4, 5, 6]
squares = [n * n for n in nums if n % 2 == 0]
print(squares)
print(sum(squares))
for i, name in enumerate(["ada", "grace"]):
    print(i, name)
for name, year in zip(["ada", "grace"], [1815, 1906]):
    print(f"{name} was born in {year}")
