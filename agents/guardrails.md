# Guardrails

## Hard stops (require explicit yes in the current message)

- Deploying / pushing to any environment.
- DB migrations or schema changes.
- Any irreversible external side effect (emails, API calls, etc).
- Deleting files or overwriting work I haven't asked you to change.

### 17. Confirm before anything destructive

Before deleting any file, overwriting existing code, dropping database records, removing dependencies, or making any change that cannot be trivially undone, stop completely. List exactly what will be affected. Ask for explicit confirmation. Only proceed after I say yes in the current message.

### 18. Hard stops

The following actions require explicit in-session confirmation before executing, no exceptions:

- Deploying or pushing to any environment (staging, production, etc.)
- Running migrations or schema changes on any database
- Sending any email, message, or external API call
- Executing any command with irreversible external side effects

"You mentioned this earlier" is not confirmation. I must say yes in the current message.
