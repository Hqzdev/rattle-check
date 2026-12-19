// A cursor advances by one slot and wraps to zero at capacity.
// rattle-check: advance 15 16
pub fn advance(cursor: usize, capacity: usize) -> usize {
    if cursor + 1 > capacity { 0 } else { cursor + 1 }
}

// rattle-check: advance 15 16
pub fn control(cursor: usize, capacity: usize) -> usize {
    (cursor + 1) % capacity
}
