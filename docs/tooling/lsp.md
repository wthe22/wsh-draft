# LSP

Editor support through a language server.

## Spec

**Source:** the owner, 2026-12-05.

A misspelt variable name is caught by tools, not by the language: an LSP flags an unused variable, so in
`set nn = $n * 2` the misspelt `nn` is flagged ([variables](../spec/core/variables.md#verdicts)).
