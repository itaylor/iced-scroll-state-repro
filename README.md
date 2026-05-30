# iced repro: `scrollable` offset is keyed by tree position, not by `.id()`

Minimal reproduction of a surprising `iced` behavior: a `scrollable`'s scroll
offset (its widget state) is reconciled across rebuilds by the widget's
**position in the element tree + its widget type**, and its `.id(...)` is
**ignored** for that purpose. `.id(...)` is used only as a target for
operations like `scrollable::scroll_to`.

The consequence: if two different views each place a `scrollable` at the same
position in their tree, swapping from one view to the other makes the second
scrollable silently **inherit the first one's scroll offset** — even though the
two scrollables have different `.id(...)`s and show completely different
content.

- **iced version:** `0.14.0` (also reproduces on the `pop-os/libcosmic` fork of
  iced master, where I first hit it).
- **Platform:** any (Linux/Wayland in our case).

## Run

```sh
cargo run
```

## Steps to reproduce

1. The app opens on **view A** — a list of rows `A — row 0 … A — row 99`.
2. Scroll the list down a good way (e.g. until `A — row 40` is near the top).
3. Click **Show B**.

**Observed:** view B (`B — row 0 … B — row 99`) appears **already scrolled** to
the same offset, even though its scrollable has id `scroll_b` (not `scroll_a`)
and view B has never been scrolled by the user. Toggling A/B back and forth, the
two distinct scrollables share a single scroll position.

**Expected:** each scrollable is identified by its own `.id(...)`, so each
should keep its own independent offset. Switching to a *different* scrollable
(different id) should start at the top (offset 0), not adopt the previous
scrollable's offset.

## Why it happens

Both views render the scrollable at the **same index** of the outer `Column`
(position `[2]`, after the controls row and the status text). During the
view→view diff, iced sees "a `scrollable` at `[2]`" in both the old and new
trees, the widget *types* match, so it **reuses the existing widget state**
(which holds the scroll offset). The `.id(...)` values (`scroll_a` vs
`scroll_b`) are never consulted during this reconciliation.

This is easy to trip over in a real app: a list view and a detail view that
both happen to put a scrollable at the same tree position will cross-contaminate
their scroll positions, and a `scroll_to(list_id, saved_offset)` issued on the
way back fights the inherited state instead of cleanly restoring it.

## Workaround (and what it proves)

Tick **“workaround: wrap B's scrollable in a Column”**, then toggle to B. With
the checkbox on, view B wraps its scrollable in an extra `Column`, so the widget
at position `[2]` is now a `Column` (in B) vs a `scrollable` (in A). The *types*
no longer match, iced rebuilds the subtree fresh, and **B correctly starts at
the top**.

That a pure structural change — with the scrollable ids left untouched — fixes
it confirms the offset is keyed by tree-position + widget-type, not by id.

## Suggested fix / discussion

It would be far less surprising if a `scrollable` (and widgets generally) with
an explicit `.id(...)` used that id as its reconciliation identity, so that two
widgets with different ids at the same tree position are treated as different
instances (fresh state), and the same id is matched across structural changes.
Today `.id(...)` only affects operation targeting, which makes the id feel like
it should establish identity even though it doesn't.
