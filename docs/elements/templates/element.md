# Name

One sentence a person can match against what they need.

## Facts

| Fact | Value |
|---|---|
| Type | `graphite_core::NameLayout`, `graphite_tui::Name`, `graphite_lunatui::Name` |
| Crate | `graphite-core`, `graphite-tui`, `graphite-lunatui` |
| Feature | always on |
| Source | `src/name.rs`, `graphite-tui/src/name.rs`, `graphite-lunatui/src/name.rs` |
| Role | none |
| Agent actions | none |
| State | What the host keeps between frames. |
| Checked at | 0.0.0 |

## When to use

What it is for, and what to use for nearby needs.

## Quick start

```rust
// Lay the element out, draw it, and resolve a point on it.
```

## Construction

| Item | Default | Effect |
|---|---|---|
| `input` | required | What it changes. |

## Appearance and states

| Part or state | How it looks | Tokens |
|---|---|---|
| A part | What it looks like. | `token` |

## Layout

How it measures and scales, and what it does when the area is too small, empty or wide.

## Input and state

What the hit test returns, who owns the state, and what the host does each frame.

## Named control and agent

| Action | How | Gap |
|---|---|---|
| focus | How it is done today. | none |
| select | How it is done today. | none |
| switch tab | How it is done today. | none |
| expand | How it is done today. | none |
| read state | How it is done today. | none |

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| An edge | What the element does. | no test yet |

## Related

- [Index](../README.md)

## Verified by

- `src/name.rs::a_test`
