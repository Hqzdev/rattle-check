package main

// Drain up to limit items from the front of a queue, preserving order.
func drain(items []int, limit int, fixed bool) []int {
	count := min(limit, len(items))
	if !fixed && count > 0 {
		count--
	}
	return items[:count]
}
