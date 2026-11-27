# Railway-oriented programming with krabik-ui-dsl

A sign-up form built as a railway, after Scott Wlaschin's
[Railway Oriented Programming](https://fsharpforfunandprofit.com/rop/).

Every step of creating an account is a function from the last step's output
to a `Result`. On success the value rides on to the next step. The first
failure switches to the failure track, which runs past every remaining step to
the end. Nothing throws, so the UI never meets an unexpected failure: it
renders whichever track the result came out on.

```text
 form ─ validate ─ canonicalize ─ check name ─ save ─ welcome mail ─▶ Created
           │                          │          │      (tee: failure
           ▼                          ▼          ▼       is a warning)
        Invalid                 Taken/Network  Storage ─────────────▶ SignupError
```

## Where each idea lives

| The article | Rust | Here |
|---|---|---|
| A two-track value | `Result<T, E>` | every step |
| One error type for the whole railway | an `enum` the steps' errors map into | `SignupError` in `signup.rs` |
| A switch: one track in, two out | `fn(T) -> Result<U, E>` | `Username::parse`, `check_username_free`, `save_account` |
| bind: plug a switch into the track | `result.and_then(switch)` or `switch(x)?` | `create_account` |
| map: lift a one-track function | `result.map(f)` | `canonicalize` in `validate` |
| map the failure track (`doubleMap`) | `result.map_err(f)` | the service's `String` becomes `SignupError::Network` |
| tee: a dead-end function on the way | `result.inspect(f)`, `rail::tee` | logging the failed welcome mail |
| try/catch: code that throws | `rail::try_catch` (`catch_unwind`) | the store that panics |
| A side effect that must not derail | a one-track step that records the failure | `send_welcome_email` turns a failed mail into a warning |
| Parallel validation: report every error | `rail::Validation`, `rail::validate3` | `validate` collects all field errors |
| Smart constructors | a type only a `parse` function makes | `Username`, `Email`, `Password` |

`rail.rs` is the toolkit: a few dozen lines with tests, for the pieces Rust
has no name for. `signup.rs` is the domain, with no UI and a test for each
track. `lib.rs` is the app.

## How the railway meets the framework

Three rules keep the railway and the UI apart:

1. **The pure part runs in `update`.** `Msg::Submit` calls `validate`
   straight away. On the failure track the field errors are in the state,
   and the next render shows them under their fields. No command, no
   waiting.
2. **The part that talks to the world runs in a `Command`.** On the success
   track `update` returns `Command::perform`, which runs `create_account` off
   the UI thread.
3. **The whole result comes back as one message.** The command answers
   `Msg::Finished(Result<Created, SignupError>)`. The state keeps the
   `Result` as it is, and `view` matches on it: a welcome card, a banner, a
   "Retry" for a network error.

```rust,ignore
Msg::Submit => match signup::validate(&self.form) {
    Err(error) => self.outcome = Some(Err(error)),
    Ok(valid) => {
        self.submitting = true;
        let services = self.services;
        return Command::perform(move || {
            Msg::Finished(signup::create_account(valid, &services))
        });
    }
},
Msg::Finished(outcome) => {
    self.submitting = false;
    self.outcome = Some(outcome);
}
```

The failure track is ordinary data, so it is tested like the success track.
There is a unit test per track in `signup.rs`, and an `update` test for each
outcome in `lib.rs`.

## Run it

```sh
krabik run                     # Android
krabik run --platform ios      # iOS simulator
cargo test --manifest-path rust/Cargo.toml
```

The **Simulate** switches make the pretend server fail, to show each track:

| Do | You see |
|---|---|
| Submit an empty form | an error under every field, at once |
| Fill in the form and submit | "Welcome, …!": the success track |
| Turn on *Name is taken* | the banner "The name … is taken"; nothing was stored |
| Turn on *Server offline* | "No connection" and a **Retry** button |
| Turn on *Store crashes* | "The account could not be saved": a panic, caught |
| Turn on *Mail fails* | the welcome card with a warning: the account exists anyway |

The UI tests walk three of these: `SignupTest.kt` (Espresso, run with
`./gradlew :app:connectedDebugAndroidTest -PkrabikAbis=arm64-v8a` in
`android/`) and `SignupUITests.swift` (XCUITest).
