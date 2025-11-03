#![no_std]

pub mod time {
    const NS_PER_SEC: u128 = 1_000_000_000;

    /// Convert counter ticks into nanoseconds using integer arithmetic.
    #[inline(always)]
    pub const fn ticks_to_ns(ticks: u64, freq_hz: u64) -> u64 {
        if freq_hz == 0 {
            return 0;
        }
        let numerator = (ticks as u128) * NS_PER_SEC;
        let denom = freq_hz as u128;
        (numerator / denom) as u64
    }

    /// Convert nanoseconds into tick units for a given counter frequency.
    #[inline(always)]
    pub const fn ns_to_ticks(ns: u64, freq_hz: u64) -> u64 {
        if freq_hz == 0 {
            return 0;
        }
        let numerator = (ns as u128) * (freq_hz as u128);
        let ticks = numerator / NS_PER_SEC;
        if ticks > u64::MAX as u128 {
            u64::MAX
        } else {
            ticks as u64
        }
    }
}
