# fractic-core

Small utilities shared by every Fractic Rust crate: `collection!` and other
macros, vector algorithms, `FxFingerprintMap`, `impl_display_with_serialize!`,
`Lockable` / `LockableArc` (closure-scoped `tokio` lock access),
`req_not_none!`, serialization helpers. Errors come from
`fractic-server-error`.

- `src/hdr/mod.rs` is the public interface: it lists every name a client can
  import, and `lib.rs` re-exports it at the crate root. Code can move behind
  it freely; a name added, renamed or removed there changes the interface.
- `README.md` is also the crate's rustdoc front page, and its examples run
  as doctests.
- Keep additions small, generic and dependency-light: a utility that needs
  an AWS SDK belongs in the matching `fractic-aws-*` crate, one that needs
  a TTY in `fractic-cli-scaffolding`. A new concern is a new file with its
  `mod` line in `lib.rs`, not an addition to `utils.rs`.
