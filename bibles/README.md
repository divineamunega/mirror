# Bundled Bibles

Mirror ships these public-domain Bibles, in OpenLP's sqlite layout:

| File | Version | Status |
| --- | --- | --- |
| `KJV.sqlite` | King James Version (1769) | Public domain (in the UK, Crown patent: see below) |
| `ASV.sqlite` | American Standard Version (1901) | Public domain |
| `WEB.sqlite` | World English Bible | Public domain, dedicated by its translators |

Each file's own `metadata` table also says "Public Domain".

They were made from OpenLP files by keeping only the 66 canonical books
(OpenLP's KJV also has the Apocrypha, filed partly under canonical book
numbers), dropping unused indexes, and compacting. Each has 31,102 verses.

The KJV is public domain everywhere except the United Kingdom, where it is
under perpetual Crown patent; churches in the UK may use it in worship.

Never add a copyrighted version here (AMP, NKJV, NIV, ESV, TPT, …). A church
adds the Bibles it's licensed to use to its own Bibles folder, and a version
there replaces a bundled one of the same name.
