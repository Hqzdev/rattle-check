#[path = "../examples/limit.rs"]
mod limit;
#[path = "../examples/ring.rs"]
mod ring;

fn main() {
    let (mut total, mut failures, mut control) = (0, 0, 0);
    for capacity in 1..=16 {
        for cursor in 0..capacity {
            let expected = if cursor == capacity - 1 {
                0
            } else {
                cursor + 1
            };
            total += 1;
            failures += usize::from(ring::advance(cursor, capacity) != expected);
            control += usize::from(ring::control(cursor, capacity) != expected);
        }
    }
    for a in [0, 1, 2, u32::MAX] {
        for b in [0, 1, 2, u32::MAX] {
            assert_eq!(limit::take(a, b), a.min(b));
        }
    }
    println!("[{total},{failures},{control}]");
}
