#![no_std]
#![deny(missing_docs)]

//!
//! This `crate` can repeat the literal N times.
//!

/// Placeholder
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
