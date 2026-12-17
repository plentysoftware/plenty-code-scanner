# screens-rust: failure

- commit: ec30b24a4e94d515caededc8425571e66d6584ea
- ref: rust
- run: https://github.com/plentysoftware/plenty-code-scanner/actions/runs/49990131823
- time: 2026-12-17T06:14:20Z

## Errors
```
               found enum `Result<Key, plenty_crypto::error::CryptoError>`
help: try wrapping the expression in `Some`
    |
115 |     let Some(key) = lock_of(k).and_then(|l| Some(l.key(password))) else {
    |                                             +++++               +
--
error: could not compile `codescanner-logic` (lib) due to 1 previous error
```
## End of the log
```
error[E0308]: mismatched types
   --> crates/logic/src/wifikey.rs:115:45
    |
115 |     let Some(key) = lock_of(k).and_then(|l| l.key(password)) else {
    |                                             ^^^^^^^^^^^^^^^ expected `Option<_>`, found `Result<Key, CryptoError>`
    |
    = note: expected enum `std::option::Option<_>`
               found enum `Result<Key, plenty_crypto::error::CryptoError>`
help: try wrapping the expression in `Some`
    |
115 |     let Some(key) = lock_of(k).and_then(|l| Some(l.key(password))) else {
    |                                             +++++               +

For more information about this error, try `rustc --explain E0308`.
error: could not compile `codescanner-logic` (lib) due to 1 previous error
```
