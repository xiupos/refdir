# The crate `refdir`

The library and the command. Cargo runs from the top. The command is behind the feature `cli` (clap), on by default; the app uses `default-features = false`.

- `tests/cases.rs` runs `../spec/cases.json`; `tests/library.rs` the rules that need folders.
- What the cases test takes values, not folders (`new_key`, `files`, `free_name`, `fetch::month`), so the cases need no disk.

## Reasons

- **BibTeX is the record.** `Bib` keeps fields in order and values as written (braces, macros like `jun`), so an entry read and written again is the same. biblatex's `RawBibliography` reads; our `to_bibtex` writes, one field a line. biblatex's typed model would rewrite values.
- `Entry::read` sets the key to the folder's name, so they never disagree.
- **Adding** refuses the same paper and frees the key with `a`, `b`, … as INSPIRE does. INSPIRE's and doi.org's keys are kept. A `.bib` argument names a file: a texkey never ends in `.bib`.
- **Fetching.** INSPIRE with `format=bibtex`; `fetch::query` turns links into `recid:`, `arxiv:`, `doi:`, else passes the text, which INSPIRE's search finds. `size=2` tells one hit from many. A DOI INSPIRE lacks goes to doi.org, whose months (`June`) become macros. `ureq`, one agent, 30 s; 5 min for a PDF. Errors are short and name the host; details go to stderr.
- **Getting again** asks INSPIRE by `eprint`, else `doi`, never doi.org (which may lack title or names). `fetch::kept` keeps the key, `keywords`, `comment`, and refuses BibTeX missing a title or names the entry has. `update` writes only with `--write`.
- **Checking** lists what a sync or a hand can make: a paper twice, keys equal ignoring case, an unreadable `entry.bib`, `.sync-conflict-` files, a missing title or names.
- The command waits 350 ms before each INSPIRE request (about 15 per 5 s allowed). `bib` adds missing keys as `texkey:KEY`, and writes each entry under the key as cited.
- **Plain text** is techxt's (`refdir::plain`), pinned, as it is alpha: check titles after updating it. An odd `$` is escaped first, or math runs to the end.
- **Finding** folds case and marks (NFD without combining marks) and needs every word.
