# The Refdir format

```
library/
  Maldacena:1997re/       an entry, named by its key
    entry.bib             its BibTeX
    hep-th-9711200.pdf    its files
    notes.tex
```

"Ignoring case" is ASCII case.

| | |
|---|---|
| **Key** | The folder's name, whatever key `entry.bib` has. Unique ignoring case. No `.` first, no white space, none of `, { } " # % \ /` |
| **`entry.bib`** | Exactly one BibTeX entry, UTF-8, any type and fields, values kept as written. If not, the folder is unreadable and left alone |
| **Tags** | `keywords`, split at commas, trimmed |
| **Namespace** | Of a tag `namespace:name`, split at the first `:`, trimmed, neither empty. The same ignoring case |
| **Note** | `comment` |
| **Files** | The folder's other files, except `.*` and `*~`. By name, ignoring case |
| **PDF** | The first file ending with `.pdf`, ignoring case |
| **Same paper** | The same `doi` or `eprint`, ignoring case. Once in a library |
| **Library's `.bib`** | Every `entry.bib`, in key order, separated by empty lines |
| **Not entries** | Folders `.*` or without `entry.bib`, free for other programs |

A program

- shows tags by namespace, in order of name, then the tags in none (the tag is still the whole text)
- writes a file as a temporary `.*` in the same folder, then renames it
- passes [`cases.json`](cases.json), these rules as examples
