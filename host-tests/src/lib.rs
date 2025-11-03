use noesis_common::time::ticks_to_ns;

pub fn sanity_check() -> bool {
    ticks_to_ns(1_000_000_000, 1_000_000_000) == 1_000_000_000
}

#[cfg(test)]
mod tests {
    use noesis_common::time::{ns_to_ticks, ticks_to_ns};
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn ticks_to_ns_monotonic(freq in 1u64..=1_000_000_000, ticks_a in 0u64..=1_000_000_000_000, ticks_b in 0u64..=1_000_000_000_000) {
            let ns_a = ticks_to_ns(ticks_a, freq);
            let ns_b = ticks_to_ns(ticks_b, freq);
            if ticks_a < ticks_b {
                prop_assert!(ns_a <= ns_b);
            } else if ticks_a > ticks_b {
                prop_assert!(ns_a >= ns_b);
            } else {
                prop_assert_eq!(ns_a, ns_b);
            }
        }
    }

    proptest! {
        #[test]
        fn roundtrip_ns(freq in 1u64..=1_000_000_000, ns in 0u64..=10_000_000_000_000) {
            let ticks = ns_to_ticks(ns, freq);
            let restored = ticks_to_ns(ticks, freq);

            let resolution = 1_000_000_000u64.saturating_div(freq).max(1);
            let tolerance = resolution + 1;
            let diff = restored.abs_diff(ns);
            prop_assert!(diff <= tolerance);
        }
    }
}
