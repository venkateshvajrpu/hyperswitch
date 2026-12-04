# Claude Code setup used for this task

> The `.claude/` artifacts that drove this work. Copy these into your **Hyperswitch fork root** `.claude/`
> directory and commit them — the brief requires committing `.claude/` (settings, skills, commands you wrote).
>
> (They're documented here as copy-paste blocks because the agent's safety guard won't let it author a live
> permissions file on your behalf — you create it so the grant is a deliberate, reviewed choice.)

## `.claude/settings.json`

Least-privilege: build / test / inspect, no destructive ops.

```json
{
  "permissions": {
    "allow": [
      "Bash(cargo build:*)",
      "Bash(cargo test:*)",
      "Bash(cargo fmt:*)",
      "Bash(cargo clippy:*)",
      "Bash(docker compose:*)",
      "Bash(docker ps:*)",
      "Bash(docker logs:*)",
      "Bash(curl:*)",
      "Bash(git status:*)",
      "Bash(git diff:*)",
      "Bash(git add:*)",
      "Bash(git commit:*)"
    ],
    "deny": [
      "Bash(rm -rf:*)"
    ]
  }
}
```

## `.claude/commands/test-routing.md`

```md
---
description: Run the cost-aware routing unit tests and summarize each test's intent
---
Run `cargo test -p cost_aware_routing`. Report pass/fail and, for each test, one line on what
behavior it proves (happy path, below-floor exclusion, graceful fallback, currency guard, JSON trace).
```

## `.claude/commands/wire-routing.md`

```md
---
description: Locate Hyperswitch's connector-selection call-site and wire in cost-aware routing
---
Use the Explore sub-agent to find the exact function where Hyperswitch decides which connector/PSP a
payment is routed to. Read the real code first — do not invent types or APIs. Then use the Plan sub-agent
to propose the minimal change that calls cost_aware_routing::decide() at that seam and logs the RoutingTrace
as JSON. Show me the plan before editing.
```

## `.claude/commands/send-test-payment.md`

```md
---
description: Produce the exact, verified curl sequence to send one test payment through the running fork
---
Hyperswitch is running locally. Read the setup output and the API reference
(https://api-reference.hyperswitch.io) and give me the exact minimal curl sequence to (1) create a
merchant + API key and (2) create one test payment. Verify every field against the running config or the
docs. Do NOT guess any field — hallucinated APIs are an auto-fail for this assignment.
```
