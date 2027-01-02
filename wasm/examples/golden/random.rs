//! Small random numbers that are the same on every run.

/// The `SplitMix64` generator.
pub struct Random(pub u64);

impl Random {
    /// The next 64 random bits.
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut bits = self.0;
        bits = (bits ^ (bits >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        bits ^ (bits >> 31)
    }

    /// A number from `low` to `high`, both included.
    pub fn range(&mut self, low: i64, high: i64) -> i64 {
        let size = high.abs_diff(low) + 1;
        low + i64::try_from(self.next() % size).expect("the ranges are small")
    }

    /// A small id or value, from 0 to `high`.
    pub fn small(&mut self, high: u32) -> u32 {
        u32::try_from(self.range(0, i64::from(high))).expect("in the range")
    }
}
