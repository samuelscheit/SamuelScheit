use super::*;
use std::cmp::Reverse;
pub struct Row<'a> {
    pub id: &'a str,
    pub tokens: u64,
    pub usage: &'a ProjectUsage,
    pub weight: u64,
}
impl Window {
    pub fn project_rows(&self, order: &str) -> Vec<Row<'_>> {
        let mut rows: Vec<_> = self
            .projects
            .iter()
            .filter_map(|(id, usage)| {
                let tokens = tokens(usage);
                let weight = if order == "time" { usage[6] } else { tokens };
                (tokens != 0 || usage[6] != 0).then_some(Row {
                    id,
                    tokens,
                    usage,
                    weight,
                })
            })
            .collect();
        rows.sort_by_key(|r| (Reverse(r.weight), Reverse(r.tokens), r.id));
        rows
    }
}
impl Activity {
    pub fn methodology(&self) -> Vec<(&'static str, Vec<String>)> {
        let sources = self
            .sources
            .iter()
            .map(|(k, &v)| {
                let name = match k.as_str() {
                    "codex" => "Codex",
                    "claude" => "Claude Code",
                    "pi" => "Pi",
                    "agy" => "Antigravity",
                    _ => "",
                };
                format!("{name} ({})", date(v))
            })
            .collect::<Vec<_>>()
            .join(", ");
        let mut git = vec![format!(
            "The history graph uses GitHub’s monthly commit and private contribution counts. GitHub reports private activity as one number across contribution types. Private repository names and commit contents are never requested. The GitHub calendar includes contributions such as commits, issues, reviews and pull requests. It uses GitHub’s own dates through {}. Streaks are measured within each year.",
            date(self.github.through)
        )];
        let title = if self.personal.training.is_some() {
            git.push("Training shows a dated snapshot of recorded running distance. Each month is rounded separately.".to_owned());
            "GitHub and training"
        } else {
            "GitHub"
        };
        let mut sections = vec![
            ("AI usage",vec![
                format!("These are estimates from local model records starting {}. A token is a piece of text processed by a model. Each call counts its new input, output, cache writes and cache reads once. Reused context can appear in many calls. Reasoning tokens are already part of output.",date(self.first_ai)),
                "Sessions include delegated agents and count on the day of their first recorded call. The importer filters repeated status events, copied conversation histories and duplicate messages. It skips WakaTime’s token counters to avoid counting the same activity twice.".to_owned(),
                format!("Latest records by source {sources}. Unrecorded sessions and other devices may be missing.")
            ]),
            ("Tracked time and projects",vec![
                format!("WakaTime records start {}. The estimate joins consecutive activity signals within {} minutes on the same day. Gaps beyond that threshold are excluded. {}Times are grouped in Europe/Berlin and may differ from WakaTime’s dashboard.",date(self.first_time),self.timeout,if self.last_time>self.dump_through{"Newer days use WakaTime’s daily summaries. "}else{""}),
                "Project totals use known workspace and repository names, including worktrees. Unmatched records contribute to the overall figures. The available records cover only part of some projects’ lifetimes.".to_owned()
            ]),
        ];
        if let (Some(first), Some(last)) = (self.first_listening, self.last_listening) {
            sections.push((
                "Listening",
                vec![format!(
                    "Spotify playback records cover {} through {}, grouped in Europe/Berlin. Total listening time sums all recorded playback duration; stream counts include plays of at least 30 seconds. Newer plays are supplemented from Spotify’s recently-played API into a local ledger.",
                    date(first),
                    date(last)
                )],
            ));
        }
        sections.push((title, git));
        sections
    }
}
