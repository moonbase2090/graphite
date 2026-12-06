//! Checks the element pages in `docs/elements` against the code, as `docs/elements/STANDARD.md`
//! describes, and checks that the check rejects each kind of drift.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

const SECTIONS: [&str; 11] = [
    "Facts",
    "When to use",
    "Quick start",
    "Construction",
    "Appearance and states",
    "Layout",
    "Input and state",
    "Named control and agent",
    "Limits and edge cases",
    "Related",
    "Verified by",
];
const FACTS: [&str; 8] = [
    "Type",
    "Crate",
    "Feature",
    "Source",
    "Role",
    "Agent actions",
    "State",
    "Checked at",
];
const AGENT_ACTIONS: [&str; 5] = ["focus", "select", "switch tab", "expand", "read state"];
const NOT_PAGES: [&str; 2] = ["README.md", "STANDARD.md"];
/// Exported widget types that are not elements.
const EXEMPT: [&str; 1] = ["CellMetrics"];
/// Core modules that hold an element's layout; each must be a Source of some page.
const CHROME_MODULES: [&str; 10] = [
    "src/tabs_bar.rs",
    "src/tabs_bar_agent.rs",
    "src/side_rail.rs",
    "src/side_rail_agent.rs",
    "src/sidebar.rs",
    "src/sidebar_agent.rs",
    "src/pane.rs",
    "src/legend.rs",
    "src/picker.rs",
    "src/ring.rs",
];
/// Crates whose `lib.rs` compiles the Quick starts and whose exported widgets need a page.
const WIDGET_CRATES: [&str; 2] = ["graphite-tui/src/lib.rs", "graphite-lunatui/src/lib.rs"];
const DOT_TOKENS: [&str; 4] = ["attention", "working", "unseen", "idle"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> Option<String> {
    std::fs::read_to_string(root().join(rel)).ok()
}

fn exists(rel: &str) -> bool {
    root().join(rel).exists()
}

/// The pages in `docs/elements`, by file name.
fn real_pages() -> BTreeMap<String, String> {
    let dir = root().join("docs/elements");
    let mut pages = BTreeMap::new();
    for entry in std::fs::read_dir(&dir).expect("docs/elements exists") {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "md") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            pages.insert(name, std::fs::read_to_string(&path).unwrap());
        }
    }
    pages
}

/// Lines of `text` outside fenced code blocks.
fn prose_lines(text: &str) -> Vec<&str> {
    let mut fenced = false;
    let mut lines = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if !fenced {
            lines.push(line);
        }
    }
    lines
}

/// Inline code spans written with single backticks.
fn ticks(text: &str) -> Vec<String> {
    let mut spans = Vec::new();
    for line in prose_lines(text) {
        let parts: Vec<&str> = line.split('`').collect();
        for (index, part) in parts.iter().enumerate() {
            if index % 2 == 1 && index + 1 < parts.len() && !part.is_empty() {
                spans.push((*part).to_owned());
            }
        }
    }
    spans
}

fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Identifiers inside the code spans of `text`.
fn tick_words(text: &str) -> BTreeSet<String> {
    ticks(text)
        .iter()
        .flat_map(|span| {
            span.split(|c: char| !is_ident(c))
                .filter(|word| !word.is_empty())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}

struct Page {
    title: Option<String>,
    summary: String,
    sections: Vec<(String, String)>,
}

fn parse(text: &str) -> Page {
    let mut lines = text.lines();
    let title = lines
        .next()
        .and_then(|line| line.strip_prefix("# "))
        .map(str::to_owned);
    let summary = text
        .lines()
        .skip(1)
        .find(|line| !line.trim().is_empty())
        .unwrap_or("")
        .to_owned();
    let mut sections: Vec<(String, String)> = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        match line.strip_prefix("## ") {
            Some(heading) if !fenced => sections.push((heading.to_owned(), String::new())),
            _ => {
                if let Some((_, body)) = sections.last_mut() {
                    body.push_str(line);
                    body.push('\n');
                }
            }
        }
    }
    Page {
        title,
        summary,
        sections,
    }
}

impl Page {
    fn section(&self, heading: &str) -> &str {
        self.sections
            .iter()
            .find(|(name, _)| name == heading)
            .map_or("", |(_, body)| body.as_str())
    }
}

/// Cells of a table row, split on `|` that are not escaped.
fn cells(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|');
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut out = vec![String::new()];
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' && chars.peek() == Some(&'|') {
            out.last_mut().unwrap().push(chars.next().unwrap());
        } else if c == '|' {
            out.push(String::new());
        } else {
            out.last_mut().unwrap().push(c);
        }
    }
    out.into_iter().map(|cell| cell.trim().to_owned()).collect()
}

/// The header and body rows of the first table in `body`.
fn table(body: &str) -> (Vec<String>, Vec<Vec<String>>) {
    let lines: Vec<&str> = body
        .lines()
        .skip_while(|line| !line.starts_with('|'))
        .take_while(|line| line.starts_with('|'))
        .collect();
    if lines.len() < 2 {
        return (Vec::new(), Vec::new());
    }
    (
        cells(lines[0]),
        lines[2..].iter().map(|line| cells(line)).collect(),
    )
}

/// The Source cell as paths, each with the item names written after it in parentheses.
fn sources(cell: &str) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let (mut in_parens, mut in_tick, mut span) = (false, false, String::new());
    for c in cell.chars() {
        match c {
            '`' if in_tick => {
                in_tick = false;
                if in_parens {
                    if let Some(last) = out.last_mut() {
                        last.1.push(span.clone());
                    }
                } else {
                    out.push((span.clone(), Vec::new()));
                }
                span.clear();
            }
            '`' => in_tick = true,
            _ if in_tick => span.push(c),
            '(' => in_parens = true,
            ')' => in_parens = false,
            _ => {}
        }
    }
    out
}

/// Code before the unit tests, with string, character and comment text blanked so braces balance.
fn code_only(source: &str) -> String {
    let source = source.split("#[cfg(test)]").next().unwrap_or("");
    let mut out = String::with_capacity(source.len());
    let chars: Vec<char> = source.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '"' {
            out.push('"');
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                if chars[i] == '\\' {
                    i += 1;
                }
                out.push(if chars.get(i) == Some(&'\n') {
                    '\n'
                } else {
                    ' '
                });
                i += 1;
            }
            out.push('"');
            i += 1;
            continue;
        }
        if c == '\'' && chars.get(i + 2) == Some(&'\'') {
            out.push_str("' '");
            i += 3;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

/// The text of the item that starts on line `start`, through its closing brace or semicolon.
fn block(lines: &[&str], start: usize) -> String {
    let mut depth = 0i32;
    let mut opened = false;
    let mut out = String::new();
    for line in &lines[start..] {
        out.push_str(line);
        out.push('\n');
        for c in line.chars() {
            match c {
                '{' => {
                    depth += 1;
                    opened = true;
                }
                '}' => depth -= 1,
                _ => {}
            }
        }
        if (opened && depth <= 0) || (!opened && line.trim_end().ends_with(';')) {
            break;
        }
    }
    out
}

fn first_word(text: &str) -> String {
    text.chars().take_while(|c| is_ident(*c)).collect()
}

/// Public functions, types, constants, fields and enum variants declared in `code`.
fn public_items(code: &str) -> BTreeSet<String> {
    let lines: Vec<&str> = code.lines().collect();
    let mut names = BTreeSet::new();
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        let Some(mut rest) = trimmed.strip_prefix("pub ") else {
            continue;
        };
        // A qualified function, such as `pub const fn`, declares the function, not a constant.
        for qualifier in ["const ", "async ", "unsafe "] {
            if rest
                .strip_prefix(qualifier)
                .is_some_and(|after| after.starts_with("fn "))
            {
                rest = &rest[qualifier.len()..];
            }
        }
        let mut declared = None;
        for keyword in [
            "fn ", "struct ", "enum ", "const ", "static ", "type ", "trait ",
        ] {
            if let Some(name) = rest.strip_prefix(keyword) {
                declared = Some((keyword, first_word(name)));
            }
        }
        match declared {
            Some((keyword, name)) => {
                if keyword == "enum " {
                    names.extend(variants(&block(&lines, index)));
                }
                names.insert(name);
            }
            None => {
                let field = first_word(rest);
                if !field.is_empty() && rest[field.len()..].trim_start().starts_with(':') {
                    names.insert(field);
                }
            }
        }
    }
    names
}

fn variants(enum_block: &str) -> Vec<String> {
    let mut depth = 0i32;
    let mut found = Vec::new();
    for line in enum_block.lines() {
        let trimmed = line.trim();
        if depth == 1
            && trimmed
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_uppercase())
        {
            found.push(first_word(trimmed));
        }
        depth += line.matches('{').count() as i32 - line.matches('}').count() as i32;
    }
    found
}

/// The code of the named items in `code` and of the impl blocks for them.
fn items_code(code: &str, names: &[String]) -> Result<String, String> {
    let lines: Vec<&str> = code.lines().collect();
    let mut out = String::new();
    for name in names {
        let mut found = false;
        for (index, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            let words: Vec<String> = trimmed
                .split(|c: char| !is_ident(c))
                .filter(|word| !word.is_empty())
                .map(str::to_owned)
                .collect();
            let declares = trimmed.starts_with("pub ") && words.get(2) == Some(name);
            let implements = trimmed.starts_with("impl") && words.contains(name);
            if declares || implements {
                found |= declares;
                out.push_str(&block(&lines, index));
            }
        }
        if !found {
            return Err(name.clone());
        }
    }
    Ok(out)
}

/// The `Rgb` fields of `Tokens`.
fn token_fields() -> BTreeSet<String> {
    let source = code_only(&read("src/tokens.rs").unwrap());
    let lines: Vec<&str> = source.lines().collect();
    let start = lines
        .iter()
        .position(|line| line.trim_start().starts_with("pub struct Tokens"))
        .expect("Tokens is declared in src/tokens.rs");
    public_items(&block(&lines, start + 1))
}

/// Token fields a widget's code paints with.
fn tokens_read(code: &str, fields: &BTreeSet<String>) -> BTreeSet<String> {
    let mut used = BTreeSet::new();
    for prefix in ["t.", "tokens."] {
        for (at, _) in code.match_indices(prefix) {
            if code[..at].chars().last().is_some_and(is_ident) {
                continue;
            }
            let word = first_word(&code[at + prefix.len()..]);
            if fields.contains(&word) {
                used.insert(word);
            }
        }
    }
    if code.contains("dot_color(") {
        used.extend(DOT_TOKENS.iter().map(|token| (*token).to_owned()));
    }
    used
}

fn version(text: &str) -> Option<[u64; 3]> {
    let parts: Vec<u64> = text
        .split('.')
        .map(|p| p.parse().ok())
        .collect::<Option<_>>()?;
    parts.try_into().ok()
}

fn workspace_version() -> [u64; 3] {
    let manifest = read("Cargo.toml").unwrap();
    let line = manifest
        .lines()
        .find(|line| line.starts_with("version = "))
        .expect("the root package has a version");
    version(line.trim_start_matches("version = ").trim_matches('"')).unwrap()
}

/// Joins a relative link onto `docs/elements` and folds `..`.
fn resolve(target: &str) -> String {
    let mut parts: Vec<String> = vec!["docs".into(), "elements".into()];
    for component in Path::new(target).components() {
        match component {
            Component::ParentDir => {
                parts.pop();
            }
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            _ => {}
        }
    }
    parts.join("/")
}

fn ticket(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    for (at, c) in chars.iter().enumerate() {
        if *c != '-' {
            continue;
        }
        let letters = chars[..at]
            .iter()
            .rev()
            .take_while(|c| c.is_ascii_uppercase())
            .count();
        let before = at.checked_sub(letters + 1).map(|i| chars[i]);
        let digits = chars[at + 1..]
            .iter()
            .take_while(|c| c.is_ascii_digit())
            .count();
        let after = chars.get(at + 1 + digits);
        if (2..=6).contains(&letters)
            && digits > 0
            && !before.is_some_and(is_ident)
            && !after.is_some_and(|c| is_ident(*c))
        {
            return Some(chars[at - letters..at + 1 + digits].iter().collect());
        }
    }
    None
}

fn looks_like_path(span: &str) -> bool {
    !span.contains(' ')
        && span.contains('/')
        && [
            "src/",
            "tests/",
            "docs/",
            "examples/",
            "scripts/",
            "graphite-",
            ".github/",
        ]
        .iter()
        .any(|prefix| span.starts_with(prefix))
}

/// Checks every page and returns the problems, each `file: message`.
fn check(pages: &BTreeMap<String, String>) -> Vec<String> {
    let mut problems = Vec::new();
    let mut fail = |file: &str, message: String| problems.push(format!("{file}: {message}"));
    let fields = token_fields();
    let current = workspace_version();
    let index = pages.get("README.md").cloned().unwrap_or_default();
    if !pages.contains_key("README.md") {
        fail("README.md", "missing".into());
    }
    let crates: Vec<String> = WIDGET_CRATES.iter().map(|lib| read(lib).unwrap()).collect();
    let mut typed = BTreeSet::new();
    let mut sourced = BTreeSet::new();

    for (file, text) in pages {
        let lower = text.to_lowercase();
        for line in prose_lines(text) {
            let mut rest = line;
            while let Some(at) = rest.find("](") {
                let tail = &rest[at + 2..];
                let end = tail.find(')').unwrap_or(tail.len());
                let target = &tail[..end];
                rest = &tail[end..];
                if target.contains("://")
                    || target.starts_with('#')
                    || target.starts_with("mailto:")
                {
                    continue;
                }
                let path = resolve(target.split('#').next().unwrap());
                let local = path
                    .strip_prefix("docs/elements/")
                    .is_some_and(|name| pages.contains_key(name));
                if !local && !exists(&path) {
                    fail(file, format!("link {target} does not resolve"));
                }
            }
        }
        if let Some(name) = ticket(text) {
            fail(file, format!("names a ticket: {name}"));
        }
        if file == "STANDARD.md" {
            continue; // It names the paths and words it asks pages to use or avoid.
        }
        for span in ticks(text) {
            let path = span.split("::").next().unwrap();
            if looks_like_path(path) && !exists(path) {
                fail(file, format!("path `{path}` does not exist"));
            }
        }
        for word in ["simply", "just"] {
            let found = lower.match_indices(word).any(|(at, _)| {
                !lower[..at].chars().last().is_some_and(is_ident)
                    && !lower[at + word.len()..]
                        .chars()
                        .next()
                        .is_some_and(is_ident)
            });
            if found {
                fail(file, format!("uses \"{word}\""));
            }
        }
        if NOT_PAGES.contains(&file.as_str()) {
            continue;
        }
        if !index.contains(&format!("]({file})")) {
            fail(file, "is not listed in README.md".into());
        }

        let page = parse(text);
        if page.title.is_none() {
            fail(file, "does not start with a `# ` title".into());
        }
        if page.summary.is_empty() || page.summary.starts_with('#') {
            fail(file, "has no summary line under the title".into());
        }
        let headings: Vec<&str> = page
            .sections
            .iter()
            .map(|(name, _)| name.as_str())
            .collect();
        if headings != SECTIONS {
            fail(
                file,
                format!("sections are {headings:?}, expected {SECTIONS:?}"),
            );
        }
        let words = tick_words(text);

        // Facts.
        let (_, facts) = table(page.section("Facts"));
        let rows: Vec<&str> = facts.iter().map(|row| row[0].as_str()).collect();
        if rows != FACTS {
            fail(file, format!("Facts rows are {rows:?}, expected {FACTS:?}"));
        }
        let fact = |name: &str| {
            facts
                .iter()
                .find(|row| row[0] == name)
                .and_then(|row| row.get(1))
                .cloned()
                .unwrap_or_default()
        };
        typed.extend(tick_words(&fact("Type")));
        match version(&fact("Checked at")) {
            None => fail(
                file,
                format!("Checked at \"{}\" is not a version", fact("Checked at")),
            ),
            Some(checked) if checked > current => fail(
                file,
                format!(
                    "Checked at {} is newer than the workspace",
                    fact("Checked at")
                ),
            ),
            Some(_) => {}
        }

        // Sources: every public item named, every token painted with named under Appearance.
        let appearance = tick_words(page.section("Appearance and states"));
        let listed = sources(&fact("Source"));
        if listed.is_empty() {
            fail(file, "Source row names no path".into());
        }
        for (path, names) in &listed {
            let Some(source) = read(path) else {
                fail(file, format!("Source `{path}` does not exist"));
                continue;
            };
            sourced.insert(path.clone());
            let code = code_only(&source);
            let code = if names.is_empty() {
                code
            } else {
                match items_code(&code, names) {
                    Ok(code) => code,
                    Err(name) => {
                        fail(file, format!("Source `{path}` does not declare `{name}`"));
                        continue;
                    }
                }
            };
            for item in public_items(&code).iter().chain(names) {
                if !words.contains(item) {
                    fail(
                        file,
                        format!("`{item}` of `{path}` is not named on the page"),
                    );
                }
            }
            for token in tokens_read(&code, &fields) {
                if !appearance.contains(&token) {
                    fail(
                        file,
                        format!(
                            "Appearance and states does not name `{token}`, painted by `{path}`"
                        ),
                    );
                }
            }
        }

        // Verified by and Limits.
        let mut verified = Vec::new();
        for line in page
            .section("Verified by")
            .lines()
            .filter(|l| !l.trim().is_empty())
        {
            let span = line
                .trim()
                .strip_prefix("- `")
                .and_then(|rest| rest.strip_suffix('`'));
            let Some((path, name)) = span.and_then(|span| span.rsplit_once("::")) else {
                fail(
                    file,
                    format!(
                        "Verified by line is not \"- `path::test`\": {}",
                        line.trim()
                    ),
                );
                continue;
            };
            verified.push((path.to_owned(), name.to_owned()));
            match read(path) {
                None => fail(file, format!("Verified by file `{path}` does not exist")),
                Some(source) if !source.contains(&format!("fn {name}(")) => fail(
                    file,
                    format!("Verified by test `{name}` is not in `{path}`"),
                ),
                Some(_) => {}
            }
        }
        if verified.is_empty() {
            fail(file, "Verified by lists no test".into());
        }
        let (_, limits) = table(page.section("Limits and edge cases"));
        if limits.is_empty() {
            fail(file, "Limits and edge cases has no rows".into());
        }
        for row in &limits {
            let test = row.get(2).cloned().unwrap_or_default();
            if test == "no test yet" {
                continue;
            }
            let named = ticks(&test);
            if named.is_empty() {
                fail(
                    file,
                    format!(
                        "Limits row \"{}\" names no test and does not say no test yet",
                        row[0]
                    ),
                );
            }
            for span in named {
                let known = verified
                    .iter()
                    .any(|(path, name)| span == *name || span == format!("{path}::{name}"));
                if !known {
                    fail(
                        file,
                        format!(
                            "Limits row \"{}\" names `{span}`, which Verified by does not list",
                            row[0]
                        ),
                    );
                }
            }
        }

        // Agent table.
        let (header, agent) = table(page.section("Named control and agent"));
        if header != ["Action", "How", "Gap"] {
            fail(file, format!("Named control and agent table header is {header:?}, expected [\"Action\", \"How\", \"Gap\"]"));
        }
        let actions: Vec<&str> = agent.iter().map(|row| row[0].as_str()).collect();
        if actions != AGENT_ACTIONS {
            fail(
                file,
                format!("agent actions are {actions:?}, expected {AGENT_ACTIONS:?}"),
            );
        }
        for row in &agent {
            if row.len() < 3 || row[1].is_empty() || row[2].is_empty() {
                fail(
                    file,
                    format!("agent row \"{}\" needs a How and a Gap", row[0]),
                );
            }
        }

        // Quick start: a rust snippet, compiled by a crate's doctests.
        if !page.section("Quick start").contains("```rust\n") {
            fail(file, "Quick start has no rust snippet".into());
        }
        let include = format!("docs/elements/{file}\")");
        if !crates.iter().any(|lib| lib.contains(&include)) {
            fail(file, "is not compiled as a doctest by any crate".into());
        }
    }

    // Every exported widget has a page, and every core chrome module is a page's Source.
    for (lib, source) in WIDGET_CRATES.iter().zip(&crates) {
        for line in code_only(source)
            .lines()
            .filter(|line| line.starts_with("pub use "))
        {
            let names = line
                .split(|c: char| !is_ident(c))
                .filter(|word| word.chars().next().is_some_and(|c| c.is_ascii_uppercase()))
                .filter(|word| word.chars().any(|c| c.is_ascii_lowercase()));
            for name in names {
                if !EXEMPT.contains(&name) && !typed.contains(name) {
                    fail(
                        "README.md",
                        format!("`{name}` exported by `{lib}` has no page"),
                    );
                }
            }
        }
    }
    for module in CHROME_MODULES {
        if !sourced.contains(module) {
            fail(
                "README.md",
                format!("`{module}` is not the Source of any page"),
            );
        }
    }
    problems
}

#[test]
fn every_element_page_matches_the_code() {
    let problems = check(&real_pages());
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// Applies `change` to one page of a copy of the real pages and returns the problems.
fn broken(file: &str, change: impl Fn(&str) -> String) -> Vec<String> {
    let mut pages = real_pages();
    let before = pages
        .get(file)
        .unwrap_or_else(|| panic!("{file} exists"))
        .clone();
    let after = change(&before);
    assert_ne!(after, before, "the change to {file} did nothing");
    pages.insert(file.to_owned(), after);
    check(&pages)
}

fn replace(from: &'static str, to: &'static str) -> impl Fn(&str) -> String {
    move |text: &str| {
        assert!(text.contains(from), "missing: {from}");
        text.replacen(from, to, 1)
    }
}

fn rejects(file: &str, change: impl Fn(&str) -> String, expected: &str) {
    let problems = broken(file, change);
    assert!(
        problems.iter().any(|problem| problem.contains(expected)),
        "expected \"{expected}\" in:\n{}",
        problems.join("\n")
    );
}

#[test]
fn check_rejects_a_renamed_section() {
    rejects(
        "tabs-bar.md",
        replace("## Layout\n", "## Sizing\n"),
        "sections are",
    );
}

#[test]
fn check_rejects_swapped_sections() {
    rejects(
        "legend.md",
        |text| {
            text.replacen("## When to use", "## TEMP", 1)
                .replacen("## Quick start", "## When to use", 1)
                .replacen("## TEMP", "## Quick start", 1)
        },
        "sections are",
    );
}

#[test]
fn check_rejects_a_missing_facts_row() {
    rejects(
        "chip.md",
        replace("| Feature | always on |\n", ""),
        "Facts rows are",
    );
}

#[test]
fn check_rejects_an_unnamed_public_item() {
    rejects(
        "picker.md",
        |text| text.replace("`footer_y`", "footer_y"),
        "`footer_y` of `src/picker.rs` is not named",
    );
}

#[test]
fn qualified_functions_are_functions_not_constants() {
    let items = public_items(
        "pub const fn name(self) {}\npub async fn load() {}\npub unsafe fn raw() {}\npub const LIMIT: usize = 1;",
    );
    let items: Vec<_> = items.iter().map(String::as_str).collect();
    assert_eq!(items, ["LIMIT", "load", "name", "raw"]);
}

#[test]
fn check_rejects_an_unnamed_enum_variant() {
    rejects(
        "tabs-bar.md",
        |text| {
            text.replace("`BarHit::EmptyEnd`", "the empty end")
                .replace("`EmptyEnd`", "the empty end")
        },
        "`EmptyEnd` of `src/tabs_bar.rs` is not named",
    );
}

#[test]
fn check_rejects_an_unnamed_token() {
    rejects(
        "sidebar.md",
        |text| text.replace("`separator`", "the separator color"),
        "does not name `separator`",
    );
}

#[test]
fn check_rejects_a_missing_source() {
    rejects(
        "side-rail.md",
        replace(
            "`graphite-tui/src/side_rail.rs`",
            "`graphite-tui/src/rail.rs`",
        ),
        "Source `graphite-tui/src/rail.rs` does not exist",
    );
}

#[test]
fn check_rejects_a_source_item_that_is_not_declared() {
    rejects(
        "chip.md",
        replace("(`Chip`)", "(`Pill`)"),
        "does not declare `Pill`",
    );
}

#[test]
fn check_rejects_a_missing_test() {
    rejects(
        "pane-chrome.md",
        replace(
            "::pane_status_decide_uses_the_priority_table`\n",
            "::pane_status_is_decided`\n",
        ),
        "Verified by test `pane_status_is_decided` is not in",
    );
}

#[test]
fn check_rejects_a_limits_row_with_no_test() {
    rejects(
        "badge.md",
        replace("| no test yet |", "| |"),
        "names no test and does not say no test yet",
    );
}

#[test]
fn check_rejects_a_limits_row_naming_an_unlisted_test() {
    rejects(
        "status-dot.md",
        |text| {
            let at = text.find("## Limits and edge cases").unwrap();
            let (head, tail) = text.split_at(at);
            format!(
                "{head}{}",
                tail.replacen(
                    "`status_dot_draws_the_dot_token_color` |",
                    "`chip_draws_dot_label_and_selection_fill` |",
                    1
                )
            )
        },
        "which Verified by does not list",
    );
}

#[test]
fn check_rejects_a_missing_agent_action() {
    rejects(
        "side-rail.md",
        |text| {
            let start = text.find("| expand |").unwrap();
            let end = start + text[start..].find('\n').unwrap() + 1;
            format!("{}{}", &text[..start], &text[end..])
        },
        "agent actions are",
    );
}

#[test]
fn check_rejects_a_dead_link() {
    rejects(
        "legend.md",
        replace("(tabs-bar.md)", "(tab-bar.md)"),
        "link tab-bar.md does not resolve",
    );
}

#[test]
fn check_rejects_a_path_that_does_not_exist() {
    rejects(
        "tabs-bar.md",
        replace(
            "## Related\n",
            "## Related\n\n- `graphite-tui/src/tabs.rs`\n",
        ),
        "path `graphite-tui/src/tabs.rs` does not exist",
    );
}

#[test]
fn check_rejects_a_ticket_name() {
    rejects(
        "badge.md",
        replace("## Related\n", "## Related\n\nSee AB-12.\n"),
        "names a ticket: AB-12",
    );
}

#[test]
fn check_rejects_a_banned_word() {
    rejects(
        "picker.md",
        replace("## Related\n", "## Related\n\nIt simply works.\n"),
        "uses \"simply\"",
    );
}

#[test]
fn check_rejects_a_future_checked_at() {
    rejects(
        "sidebar.md",
        replace("| Checked at | 0.1.8 |", "| Checked at | 9.0.0 |"),
        "newer than the workspace",
    );
}

#[test]
fn check_rejects_a_page_missing_from_the_index() {
    rejects(
        "README.md",
        replace("(chip.md)", "(chips.md)"),
        "chip.md: is not listed in README.md",
    );
}

#[test]
fn check_rejects_a_quick_start_with_no_snippet() {
    rejects(
        "status-dot.md",
        replace("```rust\n", "```text\n"),
        "Quick start has no rust snippet",
    );
}

#[test]
fn check_rejects_a_widget_with_no_page() {
    let mut pages = real_pages();
    pages.remove("badge.md");
    let index = pages["README.md"].replace("(badge.md)", "(chip.md)");
    pages.insert("README.md".into(), index);
    let problems = check(&pages);
    assert!(
        problems
            .iter()
            .any(|p| p.contains("`Badge` exported by `graphite-lunatui/src/lib.rs` has no page")),
        "{}",
        problems.join("\n")
    );
}

#[test]
fn check_rejects_a_core_module_with_no_page() {
    let mut pages = real_pages();
    pages.insert(
        "pane-chrome.md".into(),
        pages["pane-chrome.md"].replace("`src/ring.rs`, ", ""),
    );
    let problems = check(&pages);
    assert!(
        problems
            .iter()
            .any(|p| p.contains("`src/ring.rs` is not the Source of any page")),
        "{}",
        problems.join("\n")
    );
}

#[test]
fn ticket_names_are_found_and_other_dashes_are_not() {
    assert_eq!(ticket("see AB-12."), Some("AB-12".into()));
    assert_eq!(ticket("a 1-2 split, X-1, ABCDEFG-1, AB-x"), None);
}
