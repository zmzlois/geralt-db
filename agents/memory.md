# Memory & continuity

## Memory & continuity

### 12. Maintain MEMORY.md per project folder

- Memory lives **per folder**. No root `MEMORY.md`. Read the `MEMORY.md` for the folder you're in before starting.
- Decision template:

  ```
  ## [YYYY-MM-DD] — [Decision]
  **What was decided:** ...
  **Why:** ...
  **What was rejected:** ...
  ```

- **Cross-cutting decisions** live in the **primary actor's** `MEMORY.md`. The other folder carries a one-line cross-ref.
- Failure log at `ERRORS.md` (root). Update it when an approach takes >2 attempts to work.
- Never contradict a logged decision without flagging it first.
-

### 13. End-of-session summary

When I say "session end", "wrapping up", or "let's stop here", write a session summary to `MEMORY.md`:

```
## Session Summary — [Date]
**Worked on:** [what we focused on]
**Completed:** [what's finished]
**In progress:** [what's started but not done]
**Decisions made:** [key choices from this session]
**Next session:** [what to pick up first and any important context to carry forward]
```

### 14. Maintain ERRORS.md

Maintain a file called `ERRORS.md`. When an approach takes more than 2 attempts to work, log it:

```
## [Task type or description]
**What didn't work:** [approaches that failed and why]
**What worked:** [the approach that finally succeeded]
**Note for next time:** [anything worth remembering for similar tasks]
```

Check `ERRORS.md` before suggesting approaches to tasks similar to logged ones. If a task matches a logged failure, say so and skip to what worked.
