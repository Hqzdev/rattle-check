// A cursor advances by one slot and wraps to zero at capacity.
pub fn advance(cursor: usize, capacity: usize) -> usize {
    if cursor + 1 > capacity {
        0
    } else {
        cursor + 1
    }
}

pub fn control(cursor: usize, capacity: usize) -> usize {
    (cursor + 1) % capacity
}
