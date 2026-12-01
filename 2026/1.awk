NR > 1 {
	counts[$1]++
}

# https://stackoverflow.com/questions/5342782/sort-associative-array-with-awk

END {
	for (i in counts) {
		joined_counts[sprintf("%12s", counts[i]), i] = i
	}
	n = asorti(joined_counts)
	j = 0
	for (i = 1; i <= n; i++) {
		split(joined_counts[i], tmp, SUBSEP)
		indices[++j] = tmp[2]
	}
	if (part == "one") {
		print indices[num] * indices[num - 1] * indices[num - 2]
	}
	if (part == "two") {
		print indices[1] * indices[2] * indices[3]
	}
}
