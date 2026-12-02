import math
import re
import sys
from enum import Enum

rgb_max = (12, 13, 14)


class Color(Enum):
    red = 0
    green = 1
    blue = 2


data = sys.stdin.readlines()
total_sum = 0

if sys.argv[1] == "one":
    game_re = re.compile(r"^Game (\d*): (.*)")
    for i in data:
        match = game_re.search(i)
        assert match is not None
        rounds = match.group(2).split(";")
        good = True
        for j in rounds:
            shown = j.split(",")
            for k in shown:
                split = k.strip().split(" ")
                # print(split)
                if rgb_max[Color[split[1]].value] < int(split[0]):
                    good = False
        if good:
            game_id = int(match.group(1))
            total_sum += game_id


if sys.argv[1] == "two":
    game_re = re.compile(r"^Game (\d*): (.*)")
    for i in data:
        rgb_max = [0, 0, 0]
        match = game_re.search(i)
        assert match is not None
        rounds = match.group(2).split(";")
        for j in rounds:
            shown = j.split(",")
            for k in shown:
                split = k.strip().split(" ")
                rgb_max[Color[split[1]].value] = max(
                    int(split[0]), rgb_max[Color[split[1]].value]
                )
        power = math.prod(rgb_max)
        total_sum += power

print(total_sum)
