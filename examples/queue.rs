/// Read at most limit entries, preserving arrival order.
pub fn drain(items: &[u32], limit: usize, fixed: bool) -> &[u32] {
    let count = limit.min(items.len());
    let take = if fixed {
        count
    } else {
        count.saturating_sub(1)
    };
    &items[..take]
}
