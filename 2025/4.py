import sys
from logging import debug

import numpy as np
from utils import expand


data = np.array([list(i.strip()) for i in sys.stdin.readlines()])
count = 0
shape = data.shape

if sys.argv[1] == "one":
    for i, j in np.ndenumerate(data):
        if j == "@":
            around = expand(i, shape)
            around_count = 0
            for j in around:
                if data[j] == "@":
                    around_count += 1
            if around_count < 4:
                count += 1


if sys.argv[1] == "two":
    previous = -1
    while count != previous:
        previous = count
        debug(f"\n{count = }\n{data}")
        for i, j in np.ndenumerate(data):
            if j == "@":
                around = expand(i, shape)
                around_count = 0
                for j in around:
                    if data[j] == "@":
                        around_count += 1
                if around_count < 4:
                    count += 1
                    data[i] = "x"

print(count)
