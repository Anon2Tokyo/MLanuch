#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryKind {
    App,
    Setting,
    Action,
    Calc,
}

impl EntryKind {
    pub fn badge(&self) -> &'static str {
        match self {
            EntryKind::App => "APP",
            EntryKind::Setting => "SET",
            EntryKind::Action => "CMD",
            EntryKind::Calc => "CALC",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchTarget {
    ShellPath { path: String, args: Option<String> },
    Action(SystemAction),
    CopyText(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemAction {
    Lock,
    Sleep,
    Restart,
    Shutdown,
    Reload,
    Exit,
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub keywords: String,
    pub kind: EntryKind,
    pub target: LaunchTarget,
    /// Precomputed lowercase search haystack fields for zero-allocation matching
    pub title_lower: String,
    pub keywords_lower: String,
    pub pinyin_full: String,
    pub pinyin_initials: String,
}

impl Entry {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        subtitle: impl Into<String>,
        keywords: impl Into<String>,
        kind: EntryKind,
        target: LaunchTarget,
    ) -> Self {
        let title = title.into();
        let keywords = keywords.into();
        let combined = format!("{} {}", title, keywords);
        let (pinyin_full, pinyin_initials) = crate::search::build_pinyin_keys(&combined);
        let title_lower = title.to_lowercase();
        let keywords_lower = keywords.to_lowercase();

        Self {
            id: id.into(),
            title,
            subtitle: subtitle.into(),
            keywords,
            kind,
            target,
            title_lower,
            keywords_lower,
            pinyin_full,
            pinyin_initials,
        }
    }
}
