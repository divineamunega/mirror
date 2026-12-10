# 5. Bibles are OpenLP sqlite files, and only public-domain ones ship

Status: accepted

## Context

The church's Bibles are already in OpenLP's sqlite layout, some converted
from BibleShow. Several versions (AMP, NKJV, …) are copyrighted, and Mirror
will be given to other churches.

## Decision

Mirror reads any `*.sqlite` Bible in OpenLP's layout, read-only, from the
church's Bibles folder and from the public-domain Bibles it ships with
(`bibles/`: KJV, ASV, WEB). It ships no copyrighted text; each church adds
the Bibles it's licensed to use, and its files replace bundled ones of the
same name. BibleShow `.bib` import is left for later.

## Consequences

- A broken file is skipped with a log line, never a crash.
- Test fixtures are a few verses, written as SQL in the repo.
- The bundled Bibles add about 15 MB to the repository and the downloads.
