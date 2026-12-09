//! SPEC.md as lines, with its changelog sections marked as history.

use std::fs;
use std::ops::Range;
use std::path::Path;

pub struct Spec {
    pub lines: Vec<String>,
    /// Line ranges (0-based) of the changelog sections. They record old values on purpose,
    /// so checks of current claims skip them.
    history: Vec<Range<usize>>,
}

fn heading_level(line: &str) -> Option<usize> {
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    (hashes > 0 && line[hashes..].starts_with(' ')).then_some(hashes)
}

impl Spec {
    pub fn load(root: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(root.join("SPEC.md"))
            .map_err(|e| format!("reading SPEC.md: {e}"))?;
        let lines: Vec<String> = text.lines().map(str::to_owned).collect();
        let mut history = Vec::new();
        let mut in_fence = false;
        for (i, line) in lines.iter().enumerate() {
            if line.starts_with("```") {
                in_fence = !in_fence;
            }
            let Some(level) = heading_level(line).filter(|_| !in_fence) else {
                continue;
            };
            if !line.trim_end().ends_with("Changelog") {
                continue;
            }
            let end = lines[i + 1..]
                .iter()
                .position(|l| heading_level(l).is_some_and(|l| l <= level))
                .map_or(lines.len(), |p| i + 1 + p);
            history.push(i..end);
        }
        if history.len() != 2 {
            return Err(format!(
                "expected two changelog sections in SPEC.md (§17 and §B.14), found {}",
                history.len()
            ));
        }
        Ok(Self { lines, history })
    }

    pub fn is_history(&self, index: usize) -> bool {
        self.history.iter().any(|r| r.contains(&index))
    }

    /// The nearest heading above line `index`, without its `#`s.
    pub fn section_of(&self, index: usize) -> &str {
        self.lines[..=index]
            .iter()
            .rev()
            .find(|l| heading_level(l).is_some())
            .map_or("(before the first heading)", |l| {
                l.trim_start_matches('#').trim()
            })
    }

    /// Lines outside the changelogs, numbered from 1.
    pub fn current(&self) -> impl Iterator<Item = (usize, &str)> {
        self.lines
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.is_history(*i))
            .map(|(i, l)| (i + 1, l.as_str()))
    }
}
