# The crate `refdir`

The library and the command (`refdir`). What the code does not say by itself: the reasons behind
decisions, and pitfalls. `../CLAUDE.md` has what the whole repository shares; Cargo's commands
run from the top.

## Layout

A library, and the command behind the feature `cli` (clap), on by default: the app depends on
the library without it (`default-features = false`).

| Path | Contents |
|---|---|
| `src/lib.rs` | `Bib` (one BibTeX entry, its values as written), `Entry` (a folder), `Library`, adding, tags, notes, files, plain text, folding |
| `src/aux.rs` | The keys a LaTeX `.aux` cites |
| `src/fetch.rs` | Identifiers to BibTeX (INSPIRE, doi.org), PDFs (arXiv). Blocking |
| `src/main.rs` | The command |
| `tests/cases.rs` | `../spec/cases.json`, the format's rules as examples, a section each |
| `tests/library.rs` | The rules that need folders, on temporary folders |

## Core

- **BibTeX is the record.** `Bib` keeps the fields in their order and their values as written
  (text in braces, macros such as `jun` by name), so that an entry read and written again is the
  same. biblatex's `RawBibliography` reads it; our
  own `to_bibtex` writes it, one field a line, values in braces. biblatex's typed model is not
  used: it would rewrite values.
- **The folder name is the key.** `Entry::read` sets the key to the folder's name, so that the
  two never disagree; renaming an entry is renaming its folder.
- **Pure rules.** What the cases test takes values, not folders (`new_key`, `files`, `free_name`,
  `fetch::month`), so that the cases need no disk; `add` and `Entry` read the folder and call them.
- **Adding** (`refdir::add`) refuses the same paper (same `doi` or `eprint`), and makes the
  key free with `a`, `b`, … as INSPIRE does. INSPIRE's texkey is kept as it is; doi.org's key
  (`Takahashi_2006`) too.
- **BibTeX is the other way in.** What INSPIRE and doi.org do not have (books, theses, notes) is
  added from its BibTeX, as it is, under the rules of adding: `refdir add` takes a `.bib` file
  or `-`, and the app's add dialog takes text starting with `@`. A `.bib` argument is one that names a file; a texkey never ends in `.bib`.
- **Fetching.** INSPIRE is asked for BibTeX (`format=bibtex`). An
  identifier becomes INSPIRE's query (`fetch::query`): links to `recid:`, `arxiv:`, `doi:`;
  anything else as typed, since INSPIRE's search finds a bare arXiv number, DOI, or texkey.
  `size=2` tells one hit from many. A DOI INSPIRE does not have goes to doi.org, whose months
  (`June`) become BibTeX's macros (`jun`). `ureq`, one agent, 30 s; 5 minutes for a PDF.
  Errors are short sentences naming the host; the details go to stderr.
- **Getting again** (`fetch::again`) asks INSPIRE by `eprint`, else `doi`; never doi.org, whose
  BibTeX may lack the title or the names. `fetch::kept` keeps the key, `keywords`, and `comment`:
  those are the user's, the rest is INSPIRE's; and refuses BibTeX without the title, or every
  name, that the entry has. `refdir update` shows the fields that change (`refdir::changes`), and
  writes only with `--write`.
- **Checking** (`refdir check`, `refdir::problems`) lists what the format forbids but a sync or a
  hand can make: a paper twice, keys the same ignoring case, an unreadable `entry.bib`, files
  Syncthing kept in a conflict (`.sync-conflict-` in the name), and a title or names missing.
- **The command** pauses 350 ms before each INSPIRE request, as INSPIRE allows about 15 per 5
  seconds. `bib` adds the cited keys the library lacks as `texkey:KEY` under the key cited,
  and writes each entry under the key as cited, as BibTeX warns of another case. Exit status:
  0, 1 when something was not found or not done, 2 when it could not run.
- **Plain text** (titles in the list) is techxt's (`refdir::plain`), pinned, as it is in
  alpha: check the titles after updating it. An odd `$` is escaped first, or math would run to
  the end.
- **Finding** folds case and marks (NFD, without combining marks) on what `search_text` gathers,
  and needs every word (`refdir::matches`, which the app runs on each row's text, made once).
