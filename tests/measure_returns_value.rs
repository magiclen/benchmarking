//! Regression tests for https://github.com/magiclen/benchmarking/issues/3
//!
//! `Measurer::measure` should return the value produced by the measured
//! closure instead of discarding it.

use benchmarking::Measurer;

#[test]
fn measure_returns_the_closure_value() {
    let mut measurer = Measurer::default();

    let value: i32 = measurer.measure(|| 40 + 2);

    assert_eq!(value, 42);
    assert!(measurer.is_measured());
    assert_eq!(measurer.get_result().unwrap().times(), 1);
}

#[test]
fn measure_returns_owned_values_and_accumulates_measurements() {
    let mut measurer = Measurer::default();

    let first: String = measurer.measure(|| "first".to_owned());
    let second: Vec<i32> = measurer.measure(|| vec![1, 2, 3]);

    assert_eq!(first, "first");
    assert_eq!(second, vec![1, 2, 3]);
    assert_eq!(measurer.get_result().unwrap().times(), 2);
}

#[test]
fn measure_still_supports_unit_returning_closures() {
    let mut measurer = Measurer::default();

    measurer.measure(|| {});

    assert!(measurer.is_measured());
    assert_eq!(measurer.get_result().unwrap().times(), 1);
}
