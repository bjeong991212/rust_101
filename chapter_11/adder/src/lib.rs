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

    #[test]
    fn wrong_test() {
        let result = add(1, 2);
        assert_eq!(result, 4)
    }

    #[test]
    fn fail_test() {
        panic!("intentionaly failing test");
    }
}
