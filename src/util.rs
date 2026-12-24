use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// The sides of a ring of corners, each from one corner to the next and the last back to the first.
pub(crate) fn edges<T: Copy>(corners: &[T]) -> impl Iterator<Item = (T, T)> + '_ {
    let next = corners.iter().copied().cycle().skip(1);
    corners.iter().copied().zip(next)
}

/// Hashes a cell's number with one multiplication; the numbers are already spread over the grid.
#[derive(Default)]
pub(crate) struct CellHasher(u64);

impl Hasher for CellHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = (self.0.rotate_left(8) ^ u64::from(byte)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        }
    }

    fn write_u64(&mut self, value: u64) {
        self.0 = (value ^ (value >> 29)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }

    fn write_usize(&mut self, value: usize) {
        self.write_u64(value as u64);
    }
}

/// Something kept for some cells of a grid, by a number `K` for each.
pub(crate) type ByCell<K, V> = HashMap<K, V, BuildHasherDefault<CellHasher>>;

#[allow(dead_code)]
pub(crate) trait IsDivisible {
    fn is_even(&self) -> bool;
    fn is_odd(&self) -> bool;
    fn odd_ceil(&self) -> Self;
    fn odd_floor(&self) -> Self;
}

impl IsDivisible for usize {
    fn is_even(&self) -> bool {
        self.is_multiple_of(2)
    }

    fn is_odd(&self) -> bool {
        !self.is_even()
    }

    fn odd_ceil(&self) -> Self {
        if self.is_odd() { *self } else { *self + 1 }
    }

    fn odd_floor(&self) -> Self {
        match self {
            0 => 1,
            _ if self.is_even() => *self - 1,
            _ => *self,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::IsDivisible;

    #[test]
    fn parity_checks_work() {
        assert!(2usize.is_even());
        assert!(!2usize.is_odd());
        assert!(!3usize.is_even());
        assert!(3usize.is_odd());
    }

    #[test]
    fn odd_adjustments_work() {
        assert_eq!(5usize.odd_ceil(), 5);
        assert_eq!(6usize.odd_ceil(), 7);
        assert_eq!(0usize.odd_floor(), 1);
        assert_eq!(8usize.odd_floor(), 7);
        assert_eq!(9usize.odd_floor(), 9);
    }
}
