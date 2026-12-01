import sys

import numpy as np


data = [list(i.strip()) for i in sys.stdin.readlines()]
count = 0

if sys.argv[1] == "one":
    for i in data:
        one_idx = np.argmax(i[:-1])
        two_idx = np.argmax(i[one_idx + 1 :])
        joltage = int(f"{i[one_idx]}{i[two_idx + one_idx + 1]}")
        count += joltage


if sys.argv[1] == "two":
    for i in data:
        joltage = ""
        start = 0
        for j in range(-11, 1):
            if j == 0:
                index = np.argmax(i[start:])
            else:
                index = np.argmax(i[start:j])
            start += index + 1
            joltage += i[start - 1]
        count += int(joltage)

print(count)
