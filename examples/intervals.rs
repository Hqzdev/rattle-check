/// Merge two closed intervals, ordered by their left endpoint.
pub fn merge(mut left: [u32; 2], mut right: [u32; 2], fixed: bool) -> Vec<[u32; 2]> {
    if right < left {
        std::mem::swap(&mut left, &mut right);
    }
    if left[1] < right[0] {
        return vec![left, right];
    }
    let end = if fixed {
        left[1].max(right[1])
    } else {
        right[1]
    };
    vec![[left[0], end]]
}
