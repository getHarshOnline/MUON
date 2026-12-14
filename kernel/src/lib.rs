//! A caller needs to know what it can observe when it replaces a reasoning unit.
//! MUON re-exports MONAD's kernel for state, observation and resource types.
//! The proposed slot in `docs/index.md` describes what an adapter must expose
//! and when it must refuse a request. HENA would use that slot for each unit.
//! The first adapter and its conformance tests are still to be built.

pub use monad_kernel;
