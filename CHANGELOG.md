# Changelog

## 0.2.0

- Quoted payloads may contain colons, spaces, commas, `;` and `//`.
- A label too far away for its field is an error instead of being cut short.
- Numbers and registers with stray signs are rejected.
- `validate` rejects jumps that miss every instruction (new error variant `InvalidJumpTarget`).
- Hand-built instructions with missing registers no longer panic.
- README: `JE`/`JNE` take absolute addresses.
