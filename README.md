# rr-infra-autoload

DEP core for Runtime Reality Autoload:

1. Phase 1 fast scan decorators (`@fan`, `@ze`, `@hp`, `@rac`, `@pay`).
2. Build canonical signatures (`fan_id`, normalized form, source location).
3. Compute deterministic FAH (`sha3-256`).
4. Emit `meta.ail` + `meta.ail.md`.
5. Sync `fan-list.ail` registry.

## Naming migration

Canonical artifact identity file is now `meta.ail`.
Legacy `.ail-meta` is still readable through compatibility APIs.
