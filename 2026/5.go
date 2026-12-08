package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

func CombinationsWithRepetition[T any](input []T, r int) [][]T {
	if r < 0 {
		return nil
	}

	var results [][]T
	chosen := make([]T, 0, r)

	var generate func()
	generate = func() {
		if len(chosen) == r {
			results = append(results, append([]T(nil), chosen...))
			return
		}

		for _, value := range input {
			chosen = append(chosen, value)
			generate()
			chosen = chosen[:len(chosen)-1]
		}
	}

	generate()
	return results
}

type set map[int]struct{}

func (s set) add(val int) {
	s[val] = struct{}{}
}

func (s set) has(val int) bool {
	_, ok := s[val]
	return ok
}

func calculate_button(button string, time int) int {
	old_time := time
	switch button {
	case "[bksp]":
		time = (time - time%10) / 10
	case "[oct]":
		new_time, _ := strconv.Atoi(strconv.FormatInt(int64(time), 8))
		time = new_time
	case "[8]":
		time = time*10 + 8
	case "[9]":
		time = time*10 + 9
	case "[*6]":
		time = time * 6
	case "[*7]":
		time = time * 7
	case "[*9]":
		time = time * 9
	case "[/2]":
		time = time / 2
	case "[1->9]":
		new_time, _ := strconv.Atoi(strings.Replace(strconv.FormatInt(int64(time), 10), "1", "9", -1))
		time = new_time
	case "[0->5]":
		new_time, _ := strconv.Atoi(strings.Replace(strconv.FormatInt(int64(time), 10), "0", "5", -1))
		time = new_time
	}
	if time > 9999 {
		time = old_time
	}
	// fmt.Printf("%d -> %s -> %d\n", old_time, button, time)
	return time
}

func calculate_time(sequence []string) int {
	time := 0
	// fmt.Printf("Analyzing sequence: %v\n", sequence)
	for i := range sequence {
		time = calculate_button(sequence[i], time)
	}
	return time
}

// 5: [9][oct][/2]
// 36: [9][/2][*9]
// 119: [9][oct][9]
// 819: [9][*9][9]

func part_one(buttons []string) {
	all_times := set{}
	for i := 1; i <= 3; i++ {
		subsets := CombinationsWithRepetition(buttons, i)
		for j := range subsets {
			all_times.add(calculate_time(subsets[j]))
		}
	}

	time := 0
	for i := range all_times {
		time += i
	}
	fmt.Println(time)
}

func part_two(buttons []string) {
	all_times := set{}
	all_times.add(0)
	changed := true
	for changed {
		changed = false
		for time := range all_times {
			// fmt.Println(time)
			for i := range buttons {
				new := calculate_button(buttons[i], time)

				if !all_times.has(new) {
					all_times.add(new)
					changed = true
				}
			}
		}
	}

	time := 0
	for i := range all_times {
		time += i
	}
	fmt.Println(time)
}

func main() {
	scanner := bufio.NewScanner(os.Stdin)
	scanner.Scan()
	buttons := strings.Split(scanner.Text(), " ")
	switch os.Args[1] {
	case "one":
		part_one(buttons)
	case "two":
		part_two(buttons)
	}
}
