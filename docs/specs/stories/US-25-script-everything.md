# US-25. Script everything

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Command line and platforms

As a user, I want `generate`, `report` and `export`, so that I can run experiments in bulk.

- Bad input exits non-zero with a clear message.
- `amazeing list generators --json` tells a script which names it may pass; `report --json` gives figures it can
  read; `--quiet` keeps its output clean.
- Requirements: FR-CLI-3 to FR-CLI-6, FR-CLI-13.
