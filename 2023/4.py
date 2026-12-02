import re
import sys

data = sys.stdin.readlines()

if sys.argv[1] == "one":
    card_re = re.compile(r"Card .*: (.*) \| (.*)$")
    total = 0
    for i in data:
        match = card_re.search(i)
        assert match is not None
        winning = match.group(1).split()
        have = match.group(2).split()
        count = 0
        for i in have:
            if i in winning:
                count += 1
        # print(f"{winning=} | {have=} | {count=}")
        if count > 0:
            total += 2 ** (count - 1)

    print(total)


if sys.argv[1] == "two":
    card_re = re.compile(r"Card .*: (.*) \| (.*)$")
    counts: list[int] = []
    for i in data:
        match = card_re.search(i)
        assert match is not None
        winning = match.group(1).split()
        have = match.group(2).split()
        count = 0
        for i in have:
            if i in winning:
                count += 1
        counts.append(count)

    copies = [1] * len(counts)
    for i, j in enumerate(counts):
        current_count = copies[i]
        for k in range(i + 1, i + 1 + j):
            copies[k] += current_count

    print(sum(copies))
