import sys


if sys.argv[1] == "one":
    max_calories = 0
    current = 1

    for i in sys.stdin:
        if i.strip() == "":
            max_calories = max(current, max_calories)
            current = 0
        else:
            current += int(i.strip())

    max_calories = max(current, max_calories)

    print(max_calories)

if sys.argv[1] == "two":
    elves = []
    current = 0

    for i in sys.stdin:
        if i.strip() == "":
            elves.append(current)
            current = 0
        else:
            current += int(i.strip())

    elves.append(current)
    elves.sort()
    print(sum(elves[-3:]))
