# Railway-oriented programming

For applications: how to write a use case that can fail in many ways, such as
a sign-up or a checkout, as a railway in the sense of Scott Wlaschin's
[Railway Oriented Programming](https://fsharpforfunandprofit.com/rop/), and
how to show its outcome. The complete, runnable version is
[`example-rop`](../../example-rop/README.md).

## The idea in Rust

Every step is a *switch*, a function from the last step's value to a
`Result`. `?` and `and_then` connect switches, and the first `Err` runs past
every remaining step to the end. Rust has most of the vocabulary built in:

| The article | Rust |
|---|---|
| two-track value | `Result<T, E>` |
| bind | `and_then`, `?` |
| map | `map` |
| map the failure track | `map_err` |
| tee | `inspect` |

Two pieces are missing, and each is a few lines:

```rust
/// Checks that all run, whatever the others found: every error, not the
/// first. The article's "parallel validation".
type Validation<T, E> = Result<T, Vec<E>>;

fn validate2<A, B, E>(a: Validation<A, E>, b: Validation<B, E>) -> Validation<(A, B), E> {
    match (a, b) {
        (Ok(a), Ok(b)) => Ok((a, b)),
        (a, b) => Err(a.err().into_iter().flatten()
            .chain(b.err().into_iter().flatten())
            .collect()),
    }
}

/// Code that panics, put on the failure track. The article's try/catch.
fn try_catch<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
        .map_err(|_| "panicked".to_owned())
}

#[derive(Debug, PartialEq)]
enum Error {
    Invalid(Vec<&'static str>),
    Taken,
}

fn name(text: &str) -> Result<String, &'static str> {
    if text.len() >= 3 { Ok(text.to_lowercase()) } else { Err("name too short") }
}

fn age(text: &str) -> Result<u8, &'static str> {
    text.parse().map_err(|_| "age is not a number")
}

/// A railway: validate (every error), canonicalize (map), then a switch
/// (and_then).
fn sign_up(input: (&str, &str), taken: &[&str]) -> Result<(String, u8), Error> {
    validate2(name(input.0).map_err(|e| vec![e]), age(input.1).map_err(|e| vec![e]))
        .map(|(name, age)| (name.trim().to_owned(), age))
        .map_err(Error::Invalid)
        .and_then(|(name, age)| {
            if taken.contains(&name.as_str()) { Err(Error::Taken) } else { Ok((name, age)) }
        })
}

assert_eq!(sign_up(("Ada", "36"), &[]), Ok(("ada".into(), 36)));
assert_eq!(
    sign_up(("A", "x"), &[]),
    Err(Error::Invalid(vec!["name too short", "age is not a number"]))
);
assert_eq!(sign_up(("Ada", "36"), &["ada"]), Err(Error::Taken));
assert!(try_catch(|| panic!("the store closed")).is_err());
```

## Where the railway meets the framework

The railway has no idea of the UI, and the UI has no idea of the steps. They
meet in three places.

**Pure steps run in `update`.** Validation needs no outside world, so it runs
the moment the user submits, and its errors are state:

```rust,ignore
Msg::Submit => match signup::validate(&self.form) {
    Err(error) => self.outcome = Some(Err(error)),     // shown under the fields
    Ok(valid) => { /* the rest, below */ }
},
```

**Steps that talk to the world run in a `Command`.** They are slow and they
fail, so they run off the UI thread, all of them in one closure, and the
whole `Result` comes back as one message:

```rust,ignore
Ok(valid) => {
    self.submitting = true;
    let services = self.services;
    return Command::perform(move || {
        Msg::Finished(signup::create_account(valid, &services))
    });
}
```

**The view renders the result, whatever track it is on.** Keep the `Result`
in the state as it is, and match on it in `view`:

```rust,ignore
match &self.outcome {
    Some(Ok(created)) => welcome(created),
    Some(Err(SignupError::Network(_))) => banner_with_retry(),
    Some(Err(SignupError::Invalid(_))) => nothing(), // shown at the fields
    Some(Err(error)) => banner(error),
    None => nothing(),
}
```

## Habits that make it work

- **One error type for the railway**, an `enum` every step's error maps
  into with `map_err`. Its variants are what the UI distinguishes: a field
  error is shown at the field, a network error offers Retry.
- **Smart constructors.** `Username::parse` is the only way to make a
  `Username`, so later steps cannot receive an invalid one, and need no
  checks of their own.
- **Side effects that must not derail** (a welcome mail, analytics) are
  one-track steps: they record their failure as a warning in the success
  value instead of returning `Err`.
- **Services behind a trait.** The steps take `&impl Services`, so tests
  run each track with a fake, and the app's "Simulate" switches use the same
  fake to show each track on a device.
- **Tests per track.** A railway has few paths, and each is one test of a
  pure function: no UI, no device.

## What the compiler will not catch

- A step that `unwrap`s instead of returning `Err` leaves the railway: the
  panic ends the command's thread (or the whole app, in a build with
  `panic = "abort"`), and no message comes back, so the app stays
  "submitting" forever. Wrap such code in `try_catch`.
- A `Result` the view ignores. Match exhaustively on the error `enum` in
  `view`, without a `_` arm, so a new variant fails to compile until it is
  shown somewhere.
