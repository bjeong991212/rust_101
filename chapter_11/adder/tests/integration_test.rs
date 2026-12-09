use adder::add;
mod common;

#[test]
fn test_add() {
    assert_eq!(add(3, 2), 5);
}