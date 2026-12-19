package main

import (
	"fmt"
	"slices"
)

func main() {
	total, failures, control := 0, 0, 0
	for n := 0; n <= 10; n++ {
		items := make([]int, n)
		for i := range items {
			items[i] = i
		}
		for limit := 0; limit <= 12; limit++ {
			var expected []int
			for i, x := range items {
				if i >= limit {
					break
				}
				expected = append(expected, x)
			}
			total++
			if !slices.Equal(drain(items, limit, false), expected) {
				failures++
			}
			if !slices.Equal(drain(items, limit, true), expected) {
				control++
			}
		}
	}
	fmt.Printf("[%d,%d,%d]\n", total, failures, control)
}
