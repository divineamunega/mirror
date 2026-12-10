# Security

## Reporting a vulnerability

Please **don't open a public issue.** Report it privately through
[GitHub's private vulnerability reporting](https://github.com/divineamunega/mirror/security/advisories/new).
You'll get a reply within a week, and credit in the release notes if you'd
like it.

## Supported versions

Only the [latest release](https://github.com/divineamunega/mirror/releases/latest)
gets fixes.

## What's in scope

Mirror runs on the operator's computer, opens no ports of its own, and talks
to OBS only through the NDI runtime. The things most worth reporting:

- a Bible file (`.sqlite`) or saved-state file that makes Mirror crash,
  hang, or run code;
- problems in the installers or release builds;
- the `unsafe` code that loads the NDI runtime (`crates/mirror-ndi`).

Bugs in NDI itself, OBS, or DistroAV belong with those projects.
