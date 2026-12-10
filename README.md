# fractic-core

Small utilities that belong to no domain: closure-scoped access to `tokio`
locks, a map that stores a fingerprint of each key instead of the key, and
macros for collection literals, required `Option`s and `Display` from a
type's serde form.

## Use

### Locks

`Lockable` gives `tokio::sync::Mutex` and `RwLock` two methods that take the
lock, run a closure on the value and release the lock. `LockableArc` does the
same for `Arc<Mutex<T>>` and `Arc<RwLock<T>>`. The closure is not async, so
the lock is never held across an `.await`.

```rust
# #[tokio::main(flavor = "current_thread")]
# async fn main() {
use fractic_core::Lockable as _;
use tokio::sync::RwLock;

let scores = RwLock::new(vec![1, 2]);
scores.with_lock_mut(|s| s.push(3)).await;
let total: i32 = scores.with_lock(|s| s.iter().sum()).await;
assert_eq!(total, 6);
# }
```

### A map of fingerprints

`FxFingerprintMap<K, V>` stores the 64-bit `FxHasher` hash of each key in
place of the key, which saves the keys' memory when they are long.

```rust
use fractic_core::FxFingerprintMap;

let mut sizes: FxFingerprintMap<String, u64> = FxFingerprintMap::new();
sizes.insert(&"a/long/path/used/as/a/key".to_string(), 42);
assert_eq!(sizes.get("a/long/path/used/as/a/key"), Some(&42));
```

The keys cannot be listed, and two keys with the same fingerprint are one
entry: the later insert replaces the earlier value without an error. A lookup
accepts any hashable type, so it finds an entry only through a value that
hashes as the inserted key did.

### Macros

```rust
use std::collections::{BTreeSet, HashMap};

use fractic_core::{collection, req_not_none};
use fractic_server_error::{define_user_error, ServerError};

define_user_error!(InvalidRequest, "Invalid request: {details}.", { details: &str });

fn greet(name: Option<&str>) -> Result<String, ServerError> {
    req_not_none!(name, InvalidRequest);
    Ok(format!("Hello, {name}."))
}

let ports: HashMap<&str, u16> = collection! { "http" => 80, "https" => 443 };
let tags: BTreeSet<&str> = collection!["a", "b"];
assert!(greet(None).is_err());
```

| Macro | What it does |
| --- | --- |
| `collection!` | Builds any collection that implements `From` for an array, from `key => value` pairs or from values. |
| `req_not_none!` | Rebinds an `Option` variable to its value, or returns `Err(X::new("<variable> cannot be empty."))` from the enclosing function. `X` is an error declared with one `&str` argument. A closure as third argument gives the error its debug value. |
| `impl_display_with_serialize!` | Implements `Display` as the type's JSON, without the quotes when the JSON is a string. |
| `impl_deterministic_display_from_serde!` | Implements `Display` as an identifier made from the type's JSON. |

The two `Display` macros expand to calls of `serde` and `serde_json`, which
the crate that invokes them needs as dependencies of its own.

```rust
use fractic_core::{impl_deterministic_display_from_serde, impl_display_with_serialize};
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Tier {
    FreeTrial,
}
impl_display_with_serialize!(Tier);
assert_eq!(Tier::FreeTrial.to_string(), "free_trial");

#[derive(Serialize)]
enum Target {
    Region { code: String, zone: u8 },
}
impl_deterministic_display_from_serde!(Target);
let target = Target::Region { code: "eu".into(), zone: 2 };
assert_eq!(target.to_string(), "Region_{code_eu,zone_2}");
```

### Vectors

`RemoveIndices` adds `remove_indices` to `Vec`, which removes the elements at
several indices in one pass and ignores an index that is out of range.

## Status

Beta. The interface is the crate root: every public name is imported as
`fractic_core::<Name>`. It can still change between versions.
