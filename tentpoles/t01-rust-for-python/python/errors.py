# Errors: Python raises exceptions; Rust returns Result.
values = ["42", "x", "7"]
total = 0
for v in values:
    try:
        n = int(v)
        total += n
        print(f"{v}: ok")
    except ValueError:
        print(f"{v}: not a number")
print(f"sum: {total}")
