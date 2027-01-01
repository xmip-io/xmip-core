# xmip-core

The identifiers, shared types and stable public contracts every other Xmip
crate uses. It implements nothing — no provider, no protocol, no capability —
and it goes first, because every other repository depends on it
(`repository-model.md` section 10). It builds `no_std` with `alloc`; the
`std` feature, on by default, adds what needs an operating system, and
`test-support` what the estate's tests measure with.

What it holds, a file for each:

- **Identifiers** (`id.rs`): every identifier the other crates key by, each
  a UUIDv7 held as a `u128`, read strictly and written without allocating,
  and `IdGenerator`, the trait that mints them: `UuidV7Generator` under
  `uuid-v7`, or a device's own.
- **Time** (`clock.rs`): the estate's one unit, nanoseconds since the Unix
  epoch as an `i128`, from the `Clock` trait and its one production reading,
  `SystemClock` (`std`); a wire that counts seconds converts at the wire
  with `Clock::unix_seconds`. A decision's span is counted on the monotonic
  reading of the Clock it was handed, added with `clock::nanos`, read back
  with `clock::between`, and handed on as `clock::reading` to a part that
  reads no clock itself (a Library: `net`'s watched connection and HTTP/2).
  `clock::Stepped`, under `test-support`, is the estate's one test clock,
  whose wall and monotonic readings a test steps (ADR-0068, amendment
  2026-11-15).
- **The timed wait** (`wake.rs`, `std`): `wake::Wake`, the one timed wait of
  the message path, a `Condvar`'s shape whose due time is kept to the
  microsecond — on Windows a kernel event and a high-resolution waitable
  timer per waiting thread.
- **Measurement**: `fastest`, the fastest of five, the one figure the
  millisecond rule holds a measured time to; `processor_time` and `spent`,
  Xmip's own share of a Message apart from the I/O its payload needs
  (`std`); and `latency` and `held`, the latency spread and the memory held
  that a test checks (`test-support`).
- **Failure** (`error.rs`): `Failure`, the one retryable failure, and the
  macros that declare a crate's error in one line (ADR-0037). Beside it
  `Outcomes`, what each stage succeeded and failed at, reported once as a
  set, and the `Severity` and `ExecutionPhase` every audit record carries.
- **Shared bytes** (`shared_bytes.rs`): `SharedBytes`, the bytes a stream
  brought, taken over from the `Vec` they were read into and shared by every
  clone, never copied to be shared and never written to.
- **What a step keeps** (`kept.rs`, `std`): `kept::Kept`, the working state
  an opened step keeps between Streams, made once and reset, with the
  pieces a Stream is read and written through (`kept/reading.rs`,
  `kept/writing.rs`).
- **Identity**: the vocabulary the three gates share — `Mechanism` with its
  class, layer and assurance (`mechanism.rs`), `Established`, `Purpose`
  (`receive`, `operate`, `process`, `send`, and `both` for receive and send), `IdentityContext` and
  `Residency`, the one evaluation of ADR-0022's clauses 3 and 4 on the
  contexts one Host Service's or one node's work runs under, which the
  Security Report presents (`isolation.rs`, ADR-0022, amendment
  2026-12-09), and the direction of what arrives, `Arriving`. The core
  declares no mechanism: each is declared by the
  module that implements it, and a word a configuration writes is looked up
  among what the build collected (ADR-0068, amendment 2026-12-04). The
  stand-ins a test uses are under `test-support`.
- **Settings** (`settings.rs`): the shape in which every technology of every
  capability declares what a Location may set — each setting's name, kind,
  default or requirement, meaning and side — and the one reading of a
  Location's values through it (ADR-0064, amendment 2026-09-26).
- **Values** (`scalar.rs`): `ScalarValue`, the one value a promoted property
  and a structured field both are, with its one rendering as text,
  `ScalarValue::text`, which a filter's comparison and a path's write both
  use; each caller decides what a `Null` is.
- **Secrets** (`secret.rs`): `SecretName`, `SecretKind` (`password`, `key`,
  `certificate`) and `Secret`, its value overwritten when dropped and never
  printed, checked against its kind once here; and `Secrets`, the trait a
  node is handed to read one (ADR-0019, amendment 2026-10-29).
- **The audit chain** (`audit_chain.rs`, `std`): the rule every log chains
  by, once (ADR-0070 clause 5, amendment 2026-11-13). A writer's first
  record is number 1 after `FIRST`, the zero digest; each next one takes its
  number and the digest before it from its writer's `Head`; and `digest` is
  the SHA-256 of a record's canonical form, `xmip-core-library-codec`'s
  `digest`, the one estate crate this crate takes, under `std` alone. The
  file sink and Xmip Storage chain by it; the walk is the audit
  capability's.
- **Locks** (`lock.rs`, `std`): a lock taken even where another thread
  panicked holding it.

`system.rs` holds the crate's calls to the operating system behind safe
functions, and is its one file of unsafe code (ADR-0050, amendment
2026-10-17).

The identity vocabulary lives here rather than in `xmip-core-party` because
identify, authenticate and authorize need it and none of them may depend on
the Party: authenticating a secret is not the same as knowing whose it is.
ADR-0019 makes the Party the identity holder in both directions, ADR-0022
classifies every identity by how it is proven, and ADR-0009 keeps roles out
of it; `architecture.toml` carries the maturity.
