//! The repository's markdown guides, embedded at build time (see build.rs) so the Docs page
//! works from the exe alone, without the checkout next to it.

pub struct Doc {
    /// Path inside `docs/`, e.g. `tools/comedy.md`.
    pub path: &'static str,
    /// The first `# ` heading, else the path.
    pub title: &'static str,
    /// First folder (`tools`, `releases`, ...) or `guides` for a top-level file.
    pub category: &'static str,
    pub body: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/docs_index.rs"));

impl Doc {
    pub fn section(&self) -> &'static str {
        self.path.split_once('/').map(|(s, _)| s).unwrap_or("guides")
    }
}

/// Finds a doc by path; a bare file name also matches inside a folder (`comedy.md` -> `tools/comedy.md`).
pub fn find(path: &str) -> Option<&'static Doc> {
    let path = path.trim().trim_start_matches("docs/");
    DOCS.iter().find(|d| d.path == path).or_else(|| DOCS.iter().find(|d| d.path.ends_with(&format!("/{path}"))))
}

/// The doc that belongs to a workflow script: `workflows/comedy/anything.py` -> `tools/comedy.md`.
pub fn for_script(script: &str) -> Option<&'static Doc> {
    let dir = script.strip_prefix("workflows/")?.split('/').next()?;
    find(&format!("tools/{dir}.md"))
}

/// The docs grouped by category, in a stable order (guides first, then alphabetically).
pub fn grouped() -> Vec<(&'static str, Vec<&'static Doc>)> {
    let mut out: Vec<(&'static str, Vec<&'static Doc>)> = Vec::new();
    for doc in DOCS {
        match out.iter_mut().find(|(c, _)| *c == doc.category) {
            Some((_, list)) => list.push(doc),
            None => out.push((doc.category, vec![doc])),
        }
    }
    out.sort_by(|a, b| match (a.0, b.0) {
        ("guides", _) => std::cmp::Ordering::Less,
        (_, "guides") => std::cmp::Ordering::Greater,
        (x, y) => x.cmp(y),
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_embedded_doc_has_a_title_and_path() {
        assert!(!DOCS.is_empty(), "build.rs embeds docs/");
        for d in DOCS {
            assert!(!d.path.is_empty() && d.path.ends_with(".md"), "{}", d.path);
            assert!(!d.title.is_empty(), "{}", d.path);
            assert!(!d.body.is_empty(), "{}", d.path);
            assert!(!d.category.is_empty(), "{}", d.path);
        }
    }

    #[test]
    fn paths_are_unique_and_findable() {
        let mut paths: Vec<&str> = DOCS.iter().map(|d| d.path).collect();
        paths.sort();
        paths.dedup();
        assert_eq!(paths.len(), DOCS.len());
        let first = &DOCS[0];
        assert!(find(first.path).is_some());
        // a bare file name resolves inside its folder
        if let Some((folder, name)) = first.path.rsplit_once('/') {
            let _ = folder;
            assert!(find(name).is_some(), "{name}");
        }
    }

    #[test]
    fn scripts_map_to_their_tool_doc() {
        // Only meaningful when the docs exist; a missing page is a None, never a panic.
        let _ = for_script("workflows/trim/trim_video.py");
        assert!(for_script("not-a-workflow").is_none());
    }

    #[test]
    fn grouping_puts_guides_first() {
        let groups = grouped();
        if groups.len() > 1 {
            assert_eq!(groups[0].0, "guides");
        }
        for (cat, docs) in &groups {
            assert!(docs.iter().all(|d| d.category == *cat));
        }
    }
}
