use crate::catalog::{PAGE_SIZE, Project, normalized};
use std::cmp::{Ordering, Reverse};
#[derive(Clone, PartialEq, Eq)]
pub struct Search {
    pub query: String,
    pub filter: String,
    pub list: bool,
    pub order: String,
    pub limit: usize,
}
impl Default for Search {
    fn default() -> Self {
        Self {
            query: String::new(),
            filter: "All".into(),
            list: false,
            order: "featured".into(),
            limit: PAGE_SIZE,
        }
    }
}
impl Search {
    pub fn limited(&self) -> bool {
        !self.list && self.filter == "All" && self.query.trim().is_empty()
    }
    pub fn terms(&self) -> Vec<String> {
        normalized(&self.query)
            .split_whitespace()
            .map(str::to_owned)
            .collect()
    }
    pub fn accepts(&self, kind: &str, story: bool, search: &str, terms: &[String]) -> bool {
        (self.filter == "All" || self.filter == kind || self.filter == "Stories" && story)
            && terms.iter().all(|word| search.contains(word))
    }
    pub fn matches(&self, p: &Project, terms: &[String]) -> bool {
        self.accepts(p.kind.label(), p.article().is_some(), &p.search, terms)
    }
    pub fn compare(&self, a: &Rank, b: &Rank) -> Ordering {
        match self.order.as_str() {
            "name" => a.key.cmp(&b.key),
            "commits" => Reverse(a.commits)
                .cmp(&Reverse(b.commits))
                .then_with(|| a.key.cmp(&b.key)),
            "prs" => Reverse((a.prs, a.commits))
                .cmp(&Reverse((b.prs, b.commits)))
                .then_with(|| a.key.cmp(&b.key)),
            "recent" => Reverse(a.year)
                .cmp(&Reverse(b.year))
                .then_with(|| a.key.cmp(&b.key)),
            _ => Ordering::Equal,
        }
    }
}
#[derive(Clone)]
pub struct Rank {
    pub key: String,
    pub commits: u64,
    pub prs: u64,
    pub year: u16,
}
impl From<&Project> for Rank {
    fn from(p: &Project) -> Self {
        Self {
            key: p.key.clone(),
            commits: p.commits.unwrap_or_default(),
            prs: p.prs.unwrap_or_default(),
            year: p.year,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::*;
    #[test]
    fn search_indexes_repository_paths_and_project_titles_on_both_hosts() {
        let catalog = Catalog::embedded().unwrap();
        for (query, expected) in [
            ("puppeteer-stream", "Puppeteer Stream"),
            ("PUPPETEER stream", "Puppeteer Stream"),
            ("phishing.support", "Phishing Support"),
            ("WhiskeySockets/Baileys", "Baileys"),
            ("samuelscheit/llm-captcha-solver", "LLM CAPTCHA study"),
            ("https://tenorm.legal", "Tenorm"),
            ("react-native-skia-list", "React Native Skia List"),
        ] {
            let search = Search {
                query: query.into(),
                ..Default::default()
            };
            let terms = search.terms();
            let project = catalog
                .projects
                .iter()
                .find(|p| p.name == expected)
                .unwrap();
            assert!(search.matches(project, &terms), "{query}");
            assert!(search.accepts(
                project.kind.label(),
                project.article().is_some(),
                &project.search,
                &terms
            ));
        }
    }

    #[test]
    fn accents_filters_and_history() {
        assert_eq!(normalized("Wählen"), "wahlen");
        let catalog = Catalog::embedded().unwrap();
        let mut s = Search {
            query: "wHaTsApP BAILEYS".into(),
            filter: "Contributions".into(),
            ..Default::default()
        };
        let terms = s.terms();
        assert_eq!(
            catalog
                .projects
                .iter()
                .filter(|p| s.matches(p, &terms))
                .count(),
            1
        );
        s.filter = "Stories".into();
        assert_eq!(
            catalog
                .projects
                .iter()
                .filter(|p| s.matches(p, &[]))
                .count(),
            12
        );
        let mut rows: Vec<_> = catalog
            .group(Kind::Contributions)
            .into_iter()
            .map(Rank::from)
            .collect();
        for (key, _) in SORTS {
            s.order = key.into();
            rows.sort_by(|a, b| s.compare(a, b));
            assert!(rows.is_sorted_by(|a, b| !s.compare(a, b).is_gt()));
        }
    }
}
