# Gate 1 OD-03 Spike Report — string/char representation

Status: spike evidence; production helpers live in
`crates/compatibility/java_compat/src/lib.rs` (vendored into generated
projects). Prototype: `spikes/od03-string/src/main.rs`.

## Findings
- **Backing**: Rust `String` (UTF-8) with a UTF-16 *view* for all
  index-based APIs (`length`, `charAt`, `substring`), matching Java
  `String` semantics (UTF-16 code units).
- **Iterator helpers** (`utf16_len`, `char_at_utf16` via
  `encode_utf16()`): zero allocation.
- **Collecting helper** (`substring_utf16`): one `Vec<u16>` allocation
  per call (counted in the spike; the iterator alternative is cheaper
  for short slices, collecting is simpler for arbitrary ranges —
  production keeps the collecting form for substring only).
- **Surrogate-split limitation**: `substring` ranges that split a
  surrogate pair return an error/panic — documented limitation, not
  silently wrong results. Whole-pair slices behave exactly as Java.
- Timing (DEC-04 protocol, 5 reps, 10,000-char sample, 1,000 calls):
  iterator `length` is an order of magnitude cheaper than collecting
  `substring` per call; both are O(n) in UTF-16 units as expected.

## Per-method index semantics (§1.3 inventory)
- `length()`: UTF-16 code-unit count (iterator, zero allocation).
- `isEmpty()`: UTF-8 emptiness (identical for empty strings).
- `charAt(i)`: UTF-16 unit at position `i` as `u16` (iterator).
- `substring(a)` / `substring(a,b)`: UTF-16 range slice via the
  collecting helper (one `Vec<u16>` per call); out-of-range panics
  per Java `StringIndexOutOfBoundsException` behaviour.
- `indexOf/contains/startsWith/endsWith`: UTF-8 search converted to
  UTF-16 indices where an index is returned.

## Baseline #1 (UTF-16 helper allocations)
Iterator helpers allocate nothing; the collecting substring helper
allocates exactly one `Vec<u16>` per call (counted in the spike).
Production keeps this split.

## Surrogate-split disposition
Ranges splitting a surrogate pair are a **documented, user-visible
limitation** (panic on the unsupported split), never silent
corruption. Corpus cases avoid split ranges (pre-registered in the
freeze record).

## Outcome
UTF-8 backing + UTF-16 view adopted. `JavaChar = u16`; `charAt`/char
literals map to `u16`; `String.length()` = UTF-16 unit count.
