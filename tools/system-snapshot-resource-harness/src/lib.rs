//! W3.1A method investigation. No physical launcher is admitted until native evidence passes.
pub fn combined_cpu(user: u64, kernel: u64) -> Option<u64> {
    user.checked_add(kernel)
}

#[cfg(test)]
mod tests {
    #[test]
    fn checked_cpu_sum() {
        assert_eq!(super::combined_cpu(0, 0), Some(0));
        assert_eq!(super::combined_cpu(20, 30), Some(50));
        assert_eq!(super::combined_cpu(u64::MAX, 1), None);
    }
}
