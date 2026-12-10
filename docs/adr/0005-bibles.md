# 5. Bibles are OpenLP sqlite files, and only public-domain ones ship

Status: accepted

## Context

The church's Bibles are already in OpenLP's sqlite layout, some converted
from BibleShow. Several versions (AMP, NKJV, …) are copyrighted, and Mirror
will be given to other churches.

## Decision

Mirror reads any `*.sqlite` Bible in OpenLP's layout from a folder, read-only.
It ships with no copyrighted text; each church adds the Bibles it's licensed
to use. BibleShow `.bib` import is left for later.

## Consequences

- A broken file is skipped with a log line, never a crash.
- Test fixtures are a few verses, written as SQL in the repo.
