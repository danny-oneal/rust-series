# Ownership: in Python, two names can point at the same list.
a = [1, 2, 3]
b = a            # b is the same list as a
b.append(4)
print(a)         # a changed too
c = list(a)      # an independent copy
c.append(5)
print(a)
print(c)
