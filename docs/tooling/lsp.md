# LSP

Editor support through a language server.

## Spec

The LSP:

- highlights the code, completes names, goes to a definition, and shows mistakes while typing (the product
  step, settled 2026-12-05);
- flags an unused variable, which catches a misspelt name: in `set nn = $n * 2`, `nn` is never read (the
  owner, 2026-12-05).

## Discussion

Why a misspelt name is the LSP's job, not the language's: [variables](../spec/core/variables.md#rejected-ideas).
