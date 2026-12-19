//! Finite rule oracles shared by the command line and the Rust reference program.
use clap::ValueEnum;
use serde::Serialize;

#[derive(Debug, Copy, Clone, Serialize, ValueEnum, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Rule {
    Min,
    Max,
    Pages,
    Advance,
    Percent,
}

impl Rule {
    pub fn expected(self, a: u32, b: u32) -> Option<u32> {
        match self {
            Self::Min => Some(a.min(b)),
            Self::Max => Some(a.max(b)),
            Self::Pages if b > 0 => Some(a.div_ceil(b)),
            Self::Advance if a < b => Some(if a == b - 1 { 0 } else { a + 1 }),
            Self::Percent if b > 0 && a <= b => {
                let scaled = u64::from(a) * 100;
                let divisor = u64::from(b);
                u32::try_from(scaled / divisor + u64::from((scaled % divisor) * 2 >= divisor)).ok()
            }
            _ => None,
        }
    }
}

/// Generate the wire format in the same input order as rattle/src/main.rt.
/// The sentinel u32::MAX is outside all valid results on this grid.
pub fn vectors() -> impl Iterator<Item = [u32; 7]> {
    (0..=32).flat_map(|a| {
        (1..=32).map(move |b| {
            let result = |rule: Rule| rule.expected(a, b).unwrap_or(u32::MAX);
            [
                a,
                b,
                result(Rule::Min),
                result(Rule::Max),
                result(Rule::Pages),
                result(Rule::Advance),
                result(Rule::Percent),
            ]
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn boundary_safe(a in any::<u32>(), b in 1..=u32::MAX) {
            let x = a % b;
            prop_assert_eq!(Rule::Advance.expected(x,b),Some((x+1)%b));
            let exact = (200*u64::from(x)+u64::from(b))/(2*u64::from(b));
            prop_assert_eq!(Rule::Percent.expected(x,b).map(u64::from),Some(exact));
            prop_assert_eq!(Rule::Pages.expected(a,b),Some(a/b+u32::from(a%b!=0)));
        }
    }
}
