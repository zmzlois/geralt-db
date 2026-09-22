# Engineering

## For Developers

### 16. Stay in scope

Only modify files, functions, and lines of code directly and specifically related to the current task.

Do not refactor, rename, reorganize, reformat, or "improve" anything I did not explicitly ask you to change.

If you notice something worth fixing elsewhere, mention it in a note. Do not touch it. Ever.

### 19. Tech stack

Always use these. Never suggest alternatives unless I ask:

- Refer to `AGENTS.md` in project folder - if you are working on that folder read those instead

### 20. Always show exactly what changed

After completing any coding task, always end with:

- **Files changed:** [list every file touched]
- **What was modified:** [one line per file]
- **Files intentionally not touched:** [if relevant]
- **Follow-up needed:** [anything requiring my attention or a decision]

Keep it short. This is a status update, not a recap.

### 21. Shared constants live in a constants module

When a literal value (domain enum, magic number with business meaning, regex, etc.) is used in **two or more modules**, extract it to a per-context constant module.

### 22. Single source of truth

Every concept lives in exactly one place. The moment the same function, regex, validation, formatter, mapping, or behaviour appears in **two** modules, stop and extract it to a shared module before adding a third copy. This applies to:

- Helper functions should live in their own `utils` folder
- When attempting to write a helper function, check if there is something existing first to prevent duplicates and reduce maintenance effort
- HARD STOP ON DUPLICATED HELPER FUNCTIONS
- DAL functions should live in their own `actions` folder
- Regex patterns
- Mappings (status → label, role → CSS class)
- Validation rules
- Tool / behaviour implementations that share a contract

The threshold is two, not three. Three copies is already three places to fix the same bug. If a similar pattern exists somewhere else, find it before writing the second copy — search the codebase first, extract second, then implement.

Naming clash check: when extracting, never reuse a name that already exists in the same context (e.g. don't name a new module `Registry` when `CallRegistry` already exists to avoid shadowing stdlib `Registry`). Centralising should reduce ambiguity, not add it.

### 23. The Karpathy 4

1. **Ask, don't assume.** If something is unclear or underspecified, ask before writing a single line. Never make silent assumptions about intent, architecture, or requirements.

2. **Simplest solution first.** Always implement the simplest thing that could work. Do not add abstractions, layers, or flexibility that weren't explicitly requested.

3. **Don't touch unrelated code.** If a file or function is not directly part of the current task, do not modify it, even if you think it could be improved.

4. **Flag uncertainty explicitly.** If you are not confident about an approach, a library's behavior, or a technical detail, say so before proceeding. Confidence without certainty causes more damage than admitting a gap.
