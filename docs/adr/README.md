# Architecture Decision Records

Decisions about badal — what we chose, the context, and the consequences we accept. Use these when a future reader would reasonably ask *"why did we do it this way?"*

## Conventions

- **Filename**: `NNN-kebab-case-title.md`, zero-padded to three digits. Never renumber.
- **One decision per ADR.** If a decision supersedes a prior one, add a new ADR and set the old one's status to `Superseded by NNN`.
- **Status lifecycle**: `Proposed` → `Accepted` → (optionally) `Superseded` or `Deprecated`.
- Use [`template.md`](template.md) as the starting point.

## ADR vs. architecture note vs. guide

| Kind | Lives in | Answers |
|---|---|---|
| ADR | `docs/adr/` | *Why did we choose X over Y?* |
| Architecture note | `docs/architecture/` | *What non-obvious constraint is true about the code?* |
| Guide | `docs/guides/` | *How do I do X?* |

## Index

| | Decision |
|---|---|
| [001](001-port-to-cyrius.md) | Port to Cyrius, with every feature of 1.1.1 |
| [002](002-one-error-limit.md) | One error limit for every function: 1 ulp of the exact result |
| [003](003-accuracy-over-parity.md) | Accuracy wins over parity with the crate, and each conflict is written down |
| [004](004-triple-double-evaluation.md) | Evaluate in triple-double and round once |
| [005](005-hisab-as-the-math-layer.md) | hisab is the math layer, and its f64 solvers wait for more precision |
| [006](006-bridges.md) | Bridges: plain numbers in the core, a bundle where a partner's record changes |
| [007](007-clouds-as-bodies.md) | Clouds as bodies: one formula for the picture and the game |
| [008](008-the-upper-air.md) | The upper air: new functions by geometric height, beside the old ones |
