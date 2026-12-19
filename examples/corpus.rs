//! Independent reproductions of the original 690 example cases.
mod intervals;
mod limit;
mod queue;
mod ring;

use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Serialize)]
struct Measurements {
    pages_by_size: Vec<[u32; 3]>,
    cases_failures_control_failures: Counts,
}

#[derive(Serialize)]
struct Counts {
    pages: [u32; 3],
    ring: [u32; 3],
    intervals: [u32; 3],
    queue: [u32; 3],
}

fn pages(size: u32) -> [u32; 3] {
    let mut counts = [size, 0, 0];
    for records in 0u32..=30 {
        let expected = (0..records).step_by(size as usize).count() as u32;
        counts[1] += u32::from(records / size + 1 != expected);
        counts[2] += u32::from(records.div_ceil(size) != expected);
    }
    counts
}

fn positions() -> [u32; 3] {
    let mut counts = [0; 3];
    for capacity in 1..=16 {
        for index in 0..capacity {
            let expected = if index == capacity - 1 { 0 } else { index + 1 };
            counts[0] += 1;
            counts[1] += u32::from(ring::advance(index, capacity) != expected);
            counts[2] += u32::from(ring::control(index, capacity) != expected);
        }
    }
    counts
}

fn points(intervals: impl IntoIterator<Item = [u32; 2]>) -> BTreeSet<u32> {
    intervals
        .into_iter()
        .flat_map(|[start, end]| start..=end)
        .collect()
}

fn coverage() -> [u32; 3] {
    let ranges: Vec<_> = (0..5).flat_map(|a| (a..5).map(move |b| [a, b])).collect();
    let mut counts = [0; 3];
    for &lhs in &ranges {
        for &rhs in &ranges {
            counts[0] += 1;
            let expected = points([lhs, rhs]);
            for fixed in [false, true] {
                let actual = points(intervals::merge(lhs, rhs, fixed));
                counts[1 + usize::from(fixed)] += u32::from(actual != expected);
            }
        }
    }
    counts
}

fn prefixes() -> [u32; 3] {
    let mut counts = [0; 3];
    for n in 0..=10 {
        let items: Vec<_> = (0..n).collect();
        for limit in 0..=12 {
            counts[0] += 1;
            let expected: Vec<_> = items.iter().take(limit).copied().collect();
            for fixed in [false, true] {
                counts[1 + usize::from(fixed)] +=
                    u32::from(queue::drain(&items, limit, fixed) != expected);
            }
        }
    }
    counts
}

fn measure() -> Measurements {
    for a in [0, 1, 2, u32::MAX] {
        for b in [0, 1, 2, u32::MAX] {
            assert_eq!(limit::take(a, b), a.min(b));
        }
    }
    let pages_by_size: Vec<_> = (1..=6).map(pages).collect();
    let mut pages = [0; 3];
    for row in &pages_by_size {
        pages[0] += 31;
        pages[1] += row[1];
        pages[2] += row[2];
    }
    Measurements {
        pages_by_size,
        cases_failures_control_failures: Counts {
            pages,
            ring: positions(),
            intervals: coverage(),
            queue: prefixes(),
        },
    }
}

fn main() -> anyhow::Result<()> {
    println!("{}", serde_json::to_string_pretty(&measure())?);
    Ok(())
}

#[test]
fn reproduce() -> anyhow::Result<()> {
    let result = serde_json::to_value(measure())?;
    let record: serde_json::Value =
        serde_json::from_str(include_str!("../docs/measurements.json"))?;
    assert_eq!(result, record);
    Ok(())
}
