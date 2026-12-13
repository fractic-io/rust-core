//! The crate's public interface. Every name a client imports is listed here
//! and reached at the crate root; the macros (`collection!`, `req_not_none!`,
//! `impl_deterministic_display_from_serde!`, `impl_display_with_serialize!`)
//! are exported there by `#[macro_export]`.

pub use crate::algorithms_vec::RemoveIndices;
pub use crate::fx_fingerprint_map::{FxFingerprintMap, IdentityHasher, NoHash};
pub use crate::lockable::{Lockable, LockableArc};

// Named by the expansion of `impl_deterministic_display_from_serde!`.
#[doc(hidden)]
pub use crate::serialization::DeterministicDisplayFailed;
