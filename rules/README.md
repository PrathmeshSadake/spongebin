# Cleanup rules

Every folder the Clean screen knows by name is listed in these files, so you can read exactly
what the app looks for. The file name is the group the rule appears under.

| Field | Meaning |
|---|---|
| `id` | Unique, never reused |
| `app` | Who owns the data |
| `what` / `rebuild` | What it is, and what happens after it is removed. Shown in the app as written |
| `safety` | `safe`: selected by default. `review`: shown, not selected. `risky`: holds data that can't be rebuilt, listed apart and left out of totals |
| `mode` | `whole`: remove the path. `contents`: empty the folder but keep it. `each`: one row per child |
| `minAgeDays` | Leave anything changed more recently than this |
| `keepNewest` | With `each`: never list the most recently changed child |
| `process` | While one of these is running, the row is shown unselected |
| `macos` / `windows` | Paths. `~`, `%VAR%` and `*` work; `*` never crosses a folder separator |

A rule can't override the safety guard in `crates/engine/src/guard.rs`.
