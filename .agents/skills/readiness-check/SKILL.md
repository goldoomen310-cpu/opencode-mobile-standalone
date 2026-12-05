---
name: readiness-check
description: Verify OpenCode Mobile is PRODUCTION READY end-to-end (Play + F-Droid published, build/tests green, site live). Triggers: "check production readiness", "are we ready to ship", "readiness check", "is opencode-mobile live".
category: release
version: 1.1.0
---

# Readiness check

Gates are defined in `check.ts` (source of truth — do not duplicate them here).

```bash
node .agents/skills/readiness-check/check.ts          # full check
node .agents/skills/readiness-check/check.ts --quick  # published-status URLs only
```

Verdict is `PRODUCTION READY` only if every REQUIRED gate in `check.ts` passes.
