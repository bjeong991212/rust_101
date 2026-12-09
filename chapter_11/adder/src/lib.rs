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
        assert_eq!(result, 4, "{result} not equal to 4!")
    }

    #[test]
    fn fail_test() {
        panic!("intentionaly failing test");
    }

    #[test]
    #[should_panic(expected = "testing")]
    fn test_should_panic() {
        panic!("testing should_panic attribute!");
    }

    #[test]
    fn test_parse() -> Result<(), std::num::ParseIntError> {
        let number = "4fail2".parse::<i32>()?;

        assert_eq!(number, 42);

        Ok(())
    }
}
