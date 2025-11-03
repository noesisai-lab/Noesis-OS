pub fn sanity_check() -> bool {
    1 + 1 == 2
}

#[cfg(test)]
mod tests {
    use super::sanity_check;

    #[test]
    fn basic_math() {
        assert!(sanity_check());
    }
}
