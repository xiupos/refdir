//! A library as `spec/FORMAT.md` has it: a folder of entries, each a folder named by its key with `entry.bib`

pub mod aux;
pub mod fetch;

use biblatex::{RawBibliography, RawChunk};
use std::cmp::{Ordering, Reverse};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::{fs, io};

pub const ENTRY: &str = "entry.bib";

/// Text is written in braces, a macro such as `jun` bare
#[derive(Debug, Clone, PartialEq)]
pub enum Chunk {
    Text(String),
    Macro(String),
}

/// Fields in their order, values as written
#[derive(Debug, Clone, PartialEq)]
pub struct Bib {
    pub kind: String,
    pub key: String,
    pub fields: Vec<(String, Vec<Chunk>)>,
}

impl Bib {
    pub fn parse(text: &str) -> io::Result<Vec<Bib>> {
        let raw = RawBibliography::parse(text).map_err(|e| invalid(format!("not BibTeX: {e}")))?;
        let chunk = |c: &RawChunk| match c {
            RawChunk::Normal(s) => Chunk::Text((*s).to_owned()),
            RawChunk::Abbreviation(s) => Chunk::Macro((*s).to_owned()),
        };
        let bib = |e: &biblatex::RawEntry| Bib {
            kind: e.kind.v.to_lowercase(),
            key: e.key.v.to_owned(),
            fields: e
                .fields
                .iter()
                .map(|p| (p.key.v.to_owned(), p.value.v.iter().map(|c| chunk(&c.v)).collect()))
                .collect(),
        };
        Ok(raw.entries.iter().map(|e| bib(&e.v)).collect())
    }

    /// Macros by name; `None` if missing or blank
    pub fn get(&self, name: &str) -> Option<String> {
        let (_, chunks) = self.fields.iter().find(|(n, _)| n.eq_ignore_ascii_case(name))?;
        let text: String = chunks
            .iter()
            .map(|c| match c {
                Chunk::Text(t) | Chunk::Macro(t) => t.as_str(),
            })
            .collect();
        Some(text.trim().to_owned()).filter(|t| !t.is_empty())
    }

    /// In its place or at the end; an empty value removes it
    pub fn set(&mut self, name: &str, value: &str) {
        let at = self.fields.iter().position(|(n, _)| n.eq_ignore_ascii_case(name));
        match (at, value.trim().is_empty()) {
            (Some(i), true) => drop(self.fields.remove(i)),
            (Some(i), false) => self.fields[i].1 = vec![Chunk::Text(value.to_owned())],
            (None, false) => self.fields.push((name.to_owned(), vec![Chunk::Text(value.to_owned())])),
            (None, true) => {}
        }
    }

    pub fn to_bibtex(&self) -> String {
        let value = |chunks: &[Chunk]| {
            let parts: Vec<String> = chunks
                .iter()
                .map(|c| match c {
                    Chunk::Text(t) => format!("{{{t}}}"),
                    Chunk::Macro(m) => m.clone(),
                })
                .collect();
            parts.join(" # ")
        };
        let fields: String = self.fields.iter().map(|(n, v)| format!("    {n} = {},\n", value(v))).collect();
        format!("@{}{{{},\n{fields}}}\n", self.kind, self.key)
    }
}

/// No white space, none of `, { } " # % \ /`, not starting with `.`
pub fn is_key(key: &str) -> bool {
    !key.is_empty()
        && !key.starts_with('.')
        && !key.chars().any(|c| c.is_whitespace() || ",{}\"#%\\/".contains(c))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub dir: PathBuf,
    pub bib: Bib,
}

impl Entry {
    /// The key is the folder's name, whatever `entry.bib` has
    pub fn read(dir: &Path) -> io::Result<Entry> {
        let text = fs::read_to_string(dir.join(ENTRY))?;
        let mut bibs = Bib::parse(&text)?;
        if bibs.len() != 1 {
            return Err(invalid(format!("{ENTRY} has {} entries, not one", bibs.len())));
        }
        let mut bib = bibs.remove(0);
        bib.key = name(dir);
        Ok(Entry { dir: dir.to_owned(), bib })
    }

    pub fn key(&self) -> &str {
        &self.bib.key
    }

    pub fn write(&self) -> io::Result<()> {
        write_atomic(&self.dir.join(ENTRY), self.bib.to_bibtex().as_bytes())
    }

    /// `keywords`, split at commas
    pub fn tags(&self) -> Vec<String> {
        let keywords = self.bib.get("keywords").unwrap_or_default();
        keywords.split(',').map(str::trim).filter(|t| !t.is_empty()).map(str::to_owned).collect()
    }

    pub fn set_tags(&mut self, tags: &[String]) {
        self.bib.set("keywords", &tags.join(", "));
    }

    /// `comment`
    pub fn note(&self) -> String {
        self.bib.get("comment").unwrap_or_default()
    }

    pub fn set_note(&mut self, note: &str) {
        self.bib.set("comment", note);
    }

    pub fn files(&self) -> Vec<String> {
        let names = folder_names(&self.dir).unwrap_or_default();
        files(names.into_iter().filter(|n| self.dir.join(n).is_file()).collect())
    }

    pub fn pdf(&self) -> Option<PathBuf> {
        self.files().into_iter().find(|f| is_pdf(f)).map(|f| self.dir.join(f))
    }

    /// Named by [`free_name`]
    pub fn add_file(&self, name: &str, data: &[u8]) -> io::Result<PathBuf> {
        let path = self.dir.join(free_name(name, &folder_names(&self.dir)?));
        write_atomic(&path, data)?;
        Ok(path)
    }

    /// As plain text
    pub fn title(&self) -> String {
        self.bib.get("title").map(|t| plain(&t)).unwrap_or_default()
    }

    /// The authors, else the editors, as `J.M. Maldacena`, without `others`
    pub fn names(&self) -> Vec<String> {
        split_and(&self.name_list()).into_iter().filter(|n| *n != "others").map(short_name).collect()
    }

    pub fn has_others(&self) -> bool {
        split_and(&self.name_list()).last() == Some(&"others")
    }

    fn name_list(&self) -> String {
        self.bib.get("author").or_else(|| self.bib.get("editor")).unwrap_or_default()
    }

    /// As plain text; a name in braces whole
    fn first_family(&self) -> Option<String> {
        let list = self.name_list();
        let first = *split_and(&list).first()?;
        let braced = first.starts_with('{') && first.ends_with('}');
        Some(plain(if braced { first } else { family_given(first).0 })).filter(|f| !f.is_empty())
    }

    /// `J.M. Maldacena et al.`
    pub fn byline(&self) -> String {
        let list = self.name_list();
        let names = split_and(&list);
        let first = names.first().map(|n| short_name(n)).unwrap_or_default();
        if names.len() > 1 { format!("{first} et al.") } else { first }
    }

    pub fn year(&self) -> Option<String> {
        let date = self.bib.get("date").map(|d| d.chars().take(4).collect());
        self.bib.get("year").or(date)
    }

    /// 1 to 12: `month`, else `date`'s, else the arXiv number's (`2403.12345`) if in the year
    pub fn month(&self) -> Option<u32> {
        const MONTHS: [&str; 12] =
            ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
        let year: String = self.year()?.chars().take_while(char::is_ascii_digit).collect();
        let named = |m: String| {
            let m = m.to_ascii_lowercase();
            let month =
                m.parse().ok().or_else(|| MONTHS.iter().position(|n| m.starts_with(n)).map(|i| i as u32 + 1));
            month.filter(|m| (1..=12).contains(m))
        };
        let dated = || {
            let date = self.bib.get("date")?;
            (date.get(..4)? == year).then(|| named(date.get(5..7)?.to_owned())).flatten()
        };
        let eprint = || {
            let e = self.bib.get("eprint")?;
            let yymm = e.rsplit(['/', ':']).next()?.get(..4)?;
            let yy: u32 = yymm.get(..2)?.parse().ok()?;
            let century = if yy >= 91 { 1900 } else { 2000 };
            ((century + yy).to_string() == year).then(|| named(yymm[2..].to_owned())).flatten()
        };
        self.bib.get("month").and_then(named).or_else(dated).or_else(eprint)
    }

    pub fn search_text(&self) -> String {
        let fields =
            ["title", "author", "editor", "journal", "booktitle", "doi", "eprint", "keywords", "comment"];
        let mut text: Vec<String> = fields.iter().filter_map(|f| self.bib.get(f)).collect();
        text.extend([self.title(), self.names().join(" "), self.key().to_owned()]);
        text.extend(self.year());
        fold(&text.join("\n"))
    }

    pub fn matches(&self, search: &str) -> bool {
        matches(&self.search_text(), search)
    }
}

#[derive(Debug, Default)]
pub struct Library {
    pub entries: Vec<Entry>,
    pub unreadable: Vec<(PathBuf, io::Error)>,
}

impl Library {
    pub fn read(folder: &Path) -> io::Result<Library> {
        let mut library = Library::default();
        for e in fs::read_dir(folder)? {
            let dir = e?.path();
            if name(&dir).starts_with('.') || !dir.join(ENTRY).is_file() {
                continue;
            }
            match Entry::read(&dir) {
                Ok(entry) => library.entries.push(entry),
                Err(e) => library.unreadable.push((dir, e)),
            }
        }
        library.entries.sort_by(|a, b| by_name(a.key(), b.key()));
        Ok(library)
    }

    /// Ignoring ASCII case
    pub fn find(&self, key: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.key().eq_ignore_ascii_case(key))
    }
}

/// With how many entries have each
pub fn tags<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> Vec<(String, usize)> {
    let mut tags: Vec<(String, usize)> = Vec::new();
    for tag in entries.into_iter().flat_map(Entry::tags) {
        match tags.iter_mut().find(|(t, _)| *t == tag) {
            Some((_, n)) => *n += 1,
            None => tags.push((tag, 1)),
        }
    }
    tags.sort_by(|(a, _), (b, _)| by_name(a, b));
    tags
}

/// `topic:AdS/CFT` is `AdS/CFT` in `topic`; `None` if either side is blank
pub fn namespace(tag: &str) -> Option<(&str, &str)> {
    let (space, name) = tag.split_once(':')?;
    let (space, name) = (space.trim(), name.trim());
    (!space.is_empty() && !name.is_empty()).then_some((space, name))
}

/// As the places show them: by namespace ignoring ASCII case, the tags in none last
pub fn by_namespace(tags: &mut [(String, usize)]) {
    let space = |t: &str| namespace(t).map(|(s, _)| s.to_ascii_lowercase());
    tags.sort_by(|(a, _), (b, _)| {
        let (x, y) = (space(a), space(b));
        x.is_none().cmp(&y.is_none()).then_with(|| x.cmp(&y)).then_with(|| by_name(a, b))
    });
}

pub fn is_tag(tag: &str) -> bool {
    !tag.trim().is_empty() && !tag.contains(',')
}

/// A blank `new` removes `old`; a tag then twice keeps its first place. `None` without `old`
pub fn renamed(tags: &[String], old: &str, new: &str) -> Option<Vec<String>> {
    if !tags.iter().any(|t| t == old) {
        return None;
    }
    let new = new.trim();
    let mut out: Vec<String> = Vec::new();
    for tag in tags.iter().map(|t| if t == old { new } else { t }) {
        if !tag.is_empty() && !out.iter().any(|t| t == tag) {
            out.push(tag.to_owned());
        }
    }
    Some(out)
}

/// Only the entries that change
pub fn rename_tag(entries: &[Entry], old: &str, new: &str) -> Vec<Entry> {
    let rename = |e: &Entry| {
        let tags = renamed(&e.tags(), old, new)?;
        let mut e = e.clone();
        e.set_tags(&tags);
        Some(e)
    };
    entries.iter().filter_map(rename).collect()
}

pub fn add(folder: &Path, mut bib: Bib) -> io::Result<Entry> {
    let library = Library::read(folder)?;
    bib.key = new_key(&library.entries, &folder_names(folder)?, &bib)?;
    let dir = folder.join(&bib.key);
    fs::create_dir(&dir)?;
    let entry = Entry { dir, bib };
    entry.write()?;
    Ok(entry)
}

pub fn bibtex<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> String {
    entries.into_iter().map(|e| e.bib.to_bibtex()).collect::<Vec<_>>().join("\n")
}

/// The fields `new` adds (`+doi`), changes (`~title`), and removes (`-note`), in their order
pub fn changes(old: &Bib, new: &Bib) -> Vec<String> {
    let value = |bib: &Bib, name: &str| {
        bib.fields.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|f| f.1.clone())
    };
    let mut changes: Vec<String> = new
        .fields
        .iter()
        .filter_map(|(name, v)| match value(old, name) {
            None => Some(format!("+{name}")),
            Some(o) if o != *v => Some(format!("~{name}")),
            Some(_) => None,
        })
        .collect();
    changes.extend(old.fields.iter().filter(|(n, _)| value(new, n).is_none()).map(|(n, _)| format!("-{n}")));
    if old.kind != new.kind {
        changes.insert(0, format!("@{}", new.kind));
    }
    changes
}

pub fn problems(entries: &[Entry]) -> Vec<(String, String)> {
    let mut problems = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        let mut problem = |p: String| problems.push((e.key().to_owned(), p));
        if let Some(other) = same(&entries[..i], &e.bib) {
            problem(format!("the same paper as {}", other.key()));
        }
        if let Some(other) = entries[..i].iter().find(|o| o.key().eq_ignore_ascii_case(e.key())) {
            problem(format!("the same key as {}, ignoring case", other.key()));
        }
        if !is_key(e.key()) {
            problem("not a key BibTeX can hold".into());
        }
        if e.bib.get("title").is_none() {
            problem("no title".into());
        }
        if e.name_list().is_empty() {
            problem("no author or editor".into());
        }
    }
    problems
}

/// A file Syncthing kept beside another changed on both sides
pub fn is_conflict(name: &str) -> bool {
    name.contains(".sync-conflict-")
}

fn write_atomic(path: &Path, data: &[u8]) -> io::Result<()> {
    let tmp = path.with_file_name(format!(".{}.{}.tmp", name(path), std::process::id()));
    fs::write(&tmp, data)?;
    fs::rename(&tmp, path).inspect_err(|_| drop(fs::remove_file(&tmp)))
}

fn name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

fn invalid(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

/// By DOI, else arXiv number, ignoring ASCII case
fn same<'a>(entries: &'a [Entry], bib: &Bib) -> Option<&'a Entry> {
    let same = |f: &str| {
        let value = bib.get(f)?;
        entries.iter().find(|e| e.bib.get(f).is_some_and(|v| v.eq_ignore_ascii_case(&value)))
    };
    same("doi").or_else(|| same("eprint"))
}

/// `bib`'s key, else with `a`, `b`, … after it, ignoring ASCII case; refuses the same paper
pub fn new_key(entries: &[Entry], folders: &[String], bib: &Bib) -> io::Result<String> {
    if let Some(entry) = same(entries, bib) {
        let message = format!("the library has it, as {}", entry.key());
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, message));
    }
    if !is_key(&bib.key) {
        return Err(invalid(format!("{:?} cannot be a key", bib.key)));
    }
    let keys = std::iter::once(bib.key.clone()).chain(('a'..='z').map(|c| format!("{}{c}", bib.key)));
    let taken = |k: &String| folders.iter().any(|f| f.eq_ignore_ascii_case(k));
    keys.into_iter().find(|k| !taken(k)).ok_or_else(|| invalid("no free key".into()))
}

pub fn files(mut names: Vec<String>) -> Vec<String> {
    names.retain(|n| n != ENTRY && !n.starts_with('.') && !n.ends_with('~'));
    names.sort_by(|a, b| by_name(a, b));
    names
}

pub fn is_pdf(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, x)| x.eq_ignore_ascii_case("pdf"))
}

/// `-2`, `-3`, … before the extension if taken, ignoring ASCII case
pub fn free_name(name: &str, taken: &[String]) -> String {
    let name = name.trim_start_matches('.').trim_end_matches('~');
    let (stem, ext) = match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => (stem, format!(".{ext}")),
        _ => (name, String::new()),
    };
    let mut names = std::iter::once(name.to_owned()).chain((2..).map(|i| format!("{stem}-{i}{ext}")));
    names.find(|n| !taken.iter().any(|t| t.eq_ignore_ascii_case(n))).unwrap()
}

fn folder_names(dir: &Path) -> io::Result<Vec<String>> {
    Ok(fs::read_dir(dir)?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// Newest first
    Year,
    Title,
    /// By the first author's family name
    Author,
    Key,
}

impl Order {
    pub const ALL: [(Order, &str); 4] =
        [(Order::Year, "year"), (Order::Title, "title"), (Order::Author, "author"), (Order::Key, "key")];

    /// The key's for any other name
    pub fn named(name: &str) -> Order {
        Order::ALL.iter().find(|(_, n)| *n == name).map_or(Order::Key, |(o, _)| *o)
    }
}

/// `text` is folded already ([`Entry::search_text`])
pub fn matches(text: &str, search: &str) -> bool {
    fold(search).split_whitespace().all(|w| text.contains(w))
}

/// Newest first, then latest month; missing values last, ties by key
pub fn sort(entries: &mut [Entry], order: Order) {
    entries.sort_by_cached_key(|e| {
        let year = || e.year()?.split(|c: char| !c.is_ascii_digit()).next()?.parse::<i64>().ok();
        let (year, month, text) = match order {
            Order::Year => (year(), e.month(), None),
            Order::Title => (None, None, Some(fold(&e.title()))),
            Order::Author => (None, None, e.first_family().map(|f| fold(&f))),
            Order::Key => (None, None, None),
        };
        let missing = match order {
            Order::Year => year.is_none(),
            Order::Title | Order::Author => text.as_ref().is_none_or(|t| t.is_empty()),
            Order::Key => false,
        };
        (
            missing,
            -year.unwrap_or(0),
            Reverse(month.unwrap_or(0)),
            text.unwrap_or_default(),
            e.key().to_ascii_lowercase(),
            e.key().to_owned(),
        )
    });
}

/// ASCII case ignored, then by code point
fn by_name(a: &str, b: &str) -> Ordering {
    a.to_ascii_lowercase().cmp(&b.to_ascii_lowercase()).then_with(|| a.cmp(b))
}

/// At ` and ` outside braces
fn split_and(list: &str) -> Vec<&str> {
    let (mut names, mut depth, mut start) = (Vec::new(), 0, 0);
    let bytes = list.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        match b {
            b'{' => depth += 1,
            b'}' => depth -= 1,
            _ if depth == 0 && bytes[i..].len() > 5 && bytes[i..i + 5].eq_ignore_ascii_case(b" and ") => {
                names.push(list[start..i].trim());
                start = i + 5;
            }
            _ => {}
        }
    }
    names.push(list[start..].trim());
    names.into_iter().filter(|n| !n.is_empty()).collect()
}

/// `Maldacena, Juan Martin` → `J.M. Maldacena`; `{ATLAS Collaboration}` as it is
fn short_name(name: &str) -> String {
    if name.starts_with('{') && name.ends_with('}') {
        return plain(name);
    }
    let (family, given) = family_given(name);
    // `Jean-Pierre` → `J.-P.`; `S.W.` → `S.W.`
    let initial = |part: &str| -> String {
        part.split('.').filter_map(|w| w.trim().chars().next()).map(|c| format!("{c}.")).collect()
    };
    let initial = |w: &str| w.split('-').map(initial).collect::<Vec<_>>().join("-");
    let initials: String = given.split_whitespace().map(initial).collect();
    let family = plain(family);
    if initials.is_empty() { family } else { format!("{initials} {family}") }
}

fn family_given(name: &str) -> (&str, &str) {
    match name.split_once(',') {
        Some((family, given)) => (family.trim(), given.trim()),
        None => name.rsplit_once(' ').map_or((name, ""), |(given, family)| (family, given)),
    }
}

/// `$H\to\gamma\gamma$` → `H→γγ`; an odd `$` is a dollar, not math
pub fn plain(tex: &str) -> String {
    static TEX: LazyLock<techxt::Converter> = LazyLock::new(|| {
        use techxt::convert::{FontStyle, MathMode};
        let builder = techxt::Converter::builder().math_mode(MathMode::Plain).wrap_width(None);
        // Upright letters: `x`, not `𝑥`
        builder.text_font(FontStyle::Disabled).math_font(FontStyle::Disabled).build().unwrap()
    });
    let bare = |i: usize| !tex[..i].ends_with('\\');
    let dollars: Vec<usize> = tex.match_indices('$').map(|(i, _)| i).filter(|&i| bare(i)).collect();
    let odd = dollars.last().filter(|_| dollars.len() % 2 == 1);
    let mut escaped = String::new();
    for (i, c) in tex.char_indices() {
        if Some(&i) == odd {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    let text = TEX.latex_to_text(&escaped).map_or(escaped, |c| c.text);
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `Gürsey` → `gursey`
pub fn fold(text: &str) -> String {
    use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
    text.nfd().filter(|c| !is_combining_mark(*c)).collect::<String>().to_lowercase()
}
