use std::collections::HashMap;

use pinyin::ToPinyin;

use crate::model::Entry;

/// Builds lowercase full pinyin and initials strings from mixed Chinese/ASCII text.
/// Example: "蓝牙 Bluetooth" -> ("lanya bluetooth", "ly bluetooth")
pub fn build_pinyin_keys(text: &str) -> (String, String) {
    let mut full = String::with_capacity(text.len() * 2);
    let mut initials = String::with_capacity(text.len());

    for ch in text.chars() {
        if let Some(py) = ch.to_pinyin() {
            let plain = py.plain();
            full.push_str(plain);
            if let Some(first) = plain.chars().next() {
                initials.push(first);
            }
        } else if ch.is_ascii_alphanumeric() {
            let lower = ch.to_ascii_lowercase();
            full.push(lower);
            initials.push(lower);
        } else if ch.is_whitespace() || ch == '-' || ch == '_' {
            if !full.ends_with(' ') {
                full.push(' ');
            }
            if !initials.ends_with(' ') {
                initials.push(' ');
            }
        }
    }

    (full.trim().to_string(), initials.trim().to_string())
}

/// Returns up to `limit` best matching entry indices sorted by relevance + usage frequency.
pub fn search_entries(
    entries: &[Entry],
    usage: &HashMap<String, u32>,
    query: &str,
    limit: usize,
) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        let mut ranked: Vec<(usize, u32, usize)> = entries
            .iter()
            .enumerate()
            .map(|(idx, e)| (idx, usage.get(&e.id).copied().unwrap_or(0), idx))
            .collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.2.cmp(&b.2)));
        return ranked.into_iter().take(limit).map(|(idx, _, _)| idx).collect();
    }

    let q_compact: String = q.chars().filter(|c| !c.is_whitespace()).collect();
    let mut scored: Vec<(usize, i32)> = Vec::new();

    for (idx, entry) in entries.iter().enumerate() {
        if let Some(base) = score_entry(entry, &q, &q_compact) {
            let freq = usage.get(&entry.id).copied().unwrap_or(0).min(100) as i32;
            scored.push((idx, base + freq * 4));
        }
    }

    scored.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then_with(|| entries[a.0].title.len().cmp(&entries[b.0].title.len()))
            .then_with(|| entries[a.0].title.cmp(&entries[b.0].title))
    });

    scored.into_iter().take(limit).map(|(idx, _)| idx).collect()
}

fn score_entry(entry: &Entry, q: &str, q_compact: &str) -> Option<i32> {
    if entry.title_lower == q {
        return Some(1000);
    }
    if entry.title_lower.starts_with(q) {
        return Some(900);
    }
    if entry.title_lower.contains(q) {
        return Some(750);
    }
    if entry.keywords_lower.starts_with(q) {
        return Some(700);
    }
    if entry.keywords_lower.contains(q) {
        return Some(620);
    }
    if !q_compact.is_empty() {
        if entry.pinyin_initials.starts_with(q_compact) {
            return Some(680);
        }
        if entry.pinyin_full.starts_with(q_compact) {
            return Some(650);
        }
        if entry.pinyin_initials.contains(q_compact) {
            return Some(560);
        }
        if entry.pinyin_full.contains(q_compact) {
            return Some(520);
        }
        if let Some(sub) = subsequence_score(&entry.title_lower, q_compact) {
            return Some(400 + sub);
        }
        if let Some(sub) = subsequence_score(&entry.pinyin_full, q_compact) {
            return Some(300 + sub);
        }
    }
    None
}

fn subsequence_score(haystack: &str, needle: &str) -> Option<i32> {
    let mut h_iter = haystack.chars().enumerate();
    let mut last_pos: Option<usize> = None;
    let mut bonus = 0i32;

    for nc in needle.chars() {
        let mut found = None;
        for (pos, hc) in h_iter.by_ref() {
            if hc == nc {
                found = Some(pos);
                break;
            }
        }
        let pos = found?;
        if let Some(prev) = last_pos {
            if pos == prev + 1 {
                bonus += 15;
            }
        } else if pos == 0 {
            bonus += 25;
        }
        last_pos = Some(pos);
    }

    Some(bonus.min(120))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{EntryKind, LaunchTarget};

    fn make_entry(id: &str, title: &str, kw: &str) -> Entry {
        Entry::new(
            id,
            title,
            "sub",
            kw,
            EntryKind::Setting,
            LaunchTarget::ShellPath {
                path: "ms-settings:home".to_string(),
                args: None,
            },
        )
    }

    #[test]
    fn pinyin_and_chinese_search() {
        let entries = vec![
            make_entry("bt", "蓝牙和设备", "bluetooth lanya"),
            make_entry("disp", "显示设置", "display screen"),
            make_entry("chrome", "Google Chrome", "browser"),
        ];
        let usage = HashMap::new();

        // Pinyin initials
        let res = search_entries(&entries, &usage, "ly", 5);
        assert_eq!(res.first(), Some(&0));

        // Full pinyin
        let res = search_entries(&entries, &usage, "xianshi", 5);
        assert_eq!(res.first(), Some(&1));

        // Chinese exact/substring
        let res = search_entries(&entries, &usage, "蓝牙", 5);
        assert_eq!(res.first(), Some(&0));

        // Fuzzy English
        let res = search_entries(&entries, &usage, "gch", 5);
        assert_eq!(res.first(), Some(&2));
    }

    #[test]
    fn frequency_boosts_ranking() {
        let entries = vec![
            make_entry("a", "App Alpha", ""),
            make_entry("b", "App Beta", ""),
        ];
        let mut usage = HashMap::new();
        usage.insert("b".to_string(), 20);

        let res = search_entries(&entries, &usage, "app", 5);
        assert_eq!(res, vec![1, 0]);
    }
}
