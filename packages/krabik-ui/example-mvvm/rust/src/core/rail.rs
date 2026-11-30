//! The railway toolkit (copied from `example-rop`), after Scott Wlaschin's "Railway Oriented
//! Programming" (<https://fsharpforfunandprofit.com/rop/>).
//!
//! Rust already has most of it: `Result<T, E>` is the two-track type, and
//!
//! | ROP | Rust |
//! |---|---|
//! | bind: plug a switch into the track | `result.and_then(switch)`, or `switch(x)?` |
//! | map: lift a one-track function | `result.map(f)` |
//! | map the failure track (`doubleMap`) | `result.map_err(f)` |
//! | tee: a dead-end function on the way | `result.inspect(f)`, or [`tee`] |
//!
//! This module adds the three pieces Rust has no name for: [`switch`] to turn
//! a one-track function into a switch, [`try_catch`] for code that panics,
//! and [`Validation`] for checks that report every failure, not only the
//! first.

use std::panic::{AssertUnwindSafe, catch_unwind};

/// Turns a one-track function into a switch: its output is always on the
/// success track. Used where a step must have the switch's shape, such as an
/// `and_then` chain.
pub fn switch<T, U, E>(f: impl FnOnce(T) -> U) -> impl FnOnce(T) -> Result<U, E> {
    move |value| Ok(f(value))
}

/// Runs a dead-end function, one that returns nothing worth keeping such as
/// writing a log line, and passes the value on unchanged.
pub fn tee<T>(value: T, f: impl FnOnce(&T)) -> T {
    f(&value);
    value
}

/// Runs code that may panic, such as a third-party client, and puts a panic
/// on the failure track instead of ending the program.
pub fn try_catch<T, E>(f: impl FnOnce() -> T, to_error: impl FnOnce(String) -> E) -> Result<T, E> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|panic| {
        let message = panic
            .downcast_ref::<&str>()
            .map(|text| (*text).to_owned())
            .or_else(|| panic.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "panicked".to_owned());
        to_error(message)
    })
}

/// The result of checks that all run, whatever the others found: the value,
/// or every error.
///
/// Bind stops at the first failure, which is right for steps that depend on
/// each other. Checks of a form's fields do not: the user wants to hear
/// about every field at once. This is the article's "parallel validation".
pub type Validation<T, E> = Result<T, Vec<E>>;

/// One check of a [`Validation`]: its error, alone in a list.
pub fn check<T, E>(result: Result<T, E>) -> Validation<T, E> {
    result.map_err(|error| vec![error])
}

/// Combines two independent checks: both values, or the errors of both.
pub fn validate2<A, B, E>(a: Validation<A, E>, b: Validation<B, E>) -> Validation<(A, B), E> {
    match (a, b) {
        (Ok(a), Ok(b)) => Ok((a, b)),
        (a, b) => Err(a
            .err()
            .into_iter()
            .flatten()
            .chain(b.err().into_iter().flatten())
            .collect()),
    }
}

/// Combines three independent checks: all values, or the errors of all.
pub fn validate3<A, B, C, E>(
    a: Validation<A, E>,
    b: Validation<B, E>,
    c: Validation<C, E>,
) -> Validation<(A, B, C), E> {
    validate2(validate2(a, b), c).map(|((a, b), c)| (a, b, c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_switch_puts_its_output_on_the_success_track() {
        let double = switch::<_, _, String>(|x: i32| x * 2);
        assert_eq!(Ok(4).and_then(double), Ok(8));
    }

    #[test]
    fn tee_passes_the_value_on() {
        let mut seen = 0;
        assert_eq!(tee(5, |x| seen = *x), 5);
        assert_eq!(seen, 5);
    }

    #[test]
    fn try_catch_turns_a_panic_into_a_failure() {
        let ok: Result<i32, String> = try_catch(|| 1, |m| m);
        assert_eq!(ok, Ok(1));
        let failed: Result<i32, String> = try_catch(|| panic!("disk full"), |m| m);
        assert_eq!(failed, Err("disk full".to_owned()));
        let formatted: Result<i32, String> = try_catch(|| panic!("code {}", 7), |m| m);
        assert_eq!(formatted, Err("code 7".to_owned()));
    }

    #[test]
    fn validation_collects_every_error() {
        let ok = validate3(check::<_, &str>(Ok(1)), check(Ok('a')), check(Ok("x")));
        assert_eq!(ok, Ok((1, 'a', "x")));
        let failed = validate3(
            check::<i32, _>(Err("one")),
            check(Ok('a')),
            check::<&str, _>(Err("three")),
        );
        assert_eq!(failed, Err(vec!["one", "three"]));
    }
}
