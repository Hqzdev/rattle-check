//! Standalone counterpart of the Rattle program. Both use an internal grid.
fn main() {
    for [a, b, low, high, count, next, pct] in rattle_check::vectors() {
        println!("{a} {b} {low} {high} {count} {next} {pct}");
    }
}
