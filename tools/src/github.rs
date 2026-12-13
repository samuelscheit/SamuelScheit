//! Public repository facts and daily/monthly GitHub activity. Queries are
//! intentionally limited to the curated catalog and count-only timeline data.
use crate::files::{Site, atomic};
use anyhow::{Context, Result, bail, ensure};
use chrono::{Datelike, NaiveDate, Utc};
use portfolio::{
    HANDLE,
    activity::{Calendar, Month, day, months},
    catalog::{Catalog, Entry, Kind, repository},
};
use serde_json::Value;
use std::{collections::BTreeMap, process::Command};

fn graphql(selection: &str) -> Result<Value> {
    let out = Command::new("gh")
        .args([
            "api",
            "graphql",
            "--hostname",
            "github.com",
            "-f",
            &format!("query=query {{ {selection} }}"),
        ])
        .env("GH_PROMPT_DISABLED", "1")
        .output()
        .context("running the authenticated GitHub CLI")?;
    let result = serde_json::from_slice::<Value>(&out.stdout).unwrap_or_default();
    if !out.status.success()
        || !result["data"].is_object()
        || result.get("errors").is_some_and(|v| !v.is_null())
    {
        let message = result["errors"][0]["message"]
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(|| {
                String::from_utf8_lossy(&out.stderr)
                    .lines()
                    .next()
                    .unwrap_or("incomplete result")
                    .to_string()
            });
        bail!("GitHub query failed. {message}")
    }
    Ok(result["data"].clone())
}
fn calendar(
    since: NaiveDate,
    through: NaiveDate,
    mut query: impl FnMut(&str) -> Result<Value>,
) -> Result<Calendar> {
    let windows = months(since, through)?;
    let selection=(since.year()..=through.year()).map(|y|{
        let end=if y==through.year(){through}else{NaiveDate::from_ymd_opt(y,12,31).unwrap()};
        format!(r#"year{y}: contributionsCollection(from:"{y}-01-01T00:00:00Z",to:"{end}T23:59:59Z") {{ contributionCalendar {{ weeks {{ contributionDays {{ date contributionCount }} }} }} }}"#)
    }).collect::<Vec<_>>().join("\n");
    let result = query(&format!(r#"user(login:"{HANDLE}") {{ {selection} }}"#))?;
    let mut days = BTreeMap::new();
    for year in since.year()..=through.year() {
        let weeks = result["user"][format!("year{year}")]["contributionCalendar"]["weeks"]
            .as_array()
            .context("missing GitHub calendar")?;
        for week in weeks {
            for d in week["contributionDays"]
                .as_array()
                .context("incomplete GitHub week")?
            {
                let date = day(d["date"].as_str().context("missing GitHub date")?)?;
                if date.year() != year || date > through {
                    continue;
                }
                let count = d["contributionCount"]
                    .as_u64()
                    .context("invalid contribution count")?;
                ensure!(
                    days.insert(date, count).is_none(),
                    "duplicate GitHub day {date}"
                );
            }
        }
    }
    let mut months = BTreeMap::new();
    for batch in windows.chunks(8) {
        read_months(batch, &mut query, &mut months)?;
    }
    let c = Calendar {
        since,
        through,
        days,
        months,
    };
    c.clone().github()?;
    Ok(c)
}
type Period = (String, NaiveDate, NaiveDate);
fn read_months(
    periods: &[Period],
    query: &mut impl FnMut(&str) -> Result<Value>,
    months: &mut BTreeMap<String, Month>,
) -> Result<()> {
    let fields=periods.iter().enumerate().map(|(i,(_,from,to))|{
        format!(r#"m{i}: contributionsCollection(from:"{from}T00:00:00Z",to:"{to}T23:59:59Z") {{ commits: totalCommitContributions private: restrictedContributionsCount }}"#)
    }).collect::<Vec<_>>().join("\n");
    let result = match query(&format!(r#"user(login:"{HANDLE}") {{ {fields} }}"#)) {
        Ok(v) => v,
        Err(err)
            if periods.len() > 1
                && ["timeout", "timed out", "resource limit", "502", "504"]
                    .iter()
                    .any(|k| err.to_string().to_lowercase().contains(k)) =>
        {
            let (left, right) = periods.split_at(periods.len() / 2);
            read_months(left, query, months)?;
            return read_months(right, query, months);
        }
        Err(err) => return Err(err),
    };
    for (i, (key, _, _)) in periods.iter().enumerate() {
        let row: Month = serde_json::from_value(result["user"][format!("m{i}")].clone())
            .with_context(|| format!("incomplete GitHub month {key}"))?;
        ensure!(
            months.insert(key.clone(), row).is_none(),
            "duplicate GitHub month"
        );
    }
    Ok(())
}
fn queries(items: &[Entry], id: &str) -> Vec<String> {
    let quoted = serde_json::to_string(id).unwrap();
    items.iter().enumerate().filter_map(|(i,p)|{
        let(owner,name)=repository(&p.url)?;
        let(history,prs)=if p.kind==Kind::Contributions{
            (format!("defaultBranchRef {{ target {{ ... on Commit {{ history(first:1,author:{{id:{quoted}}}) {{ totalCount }} }} }} }}"),
             format!(r#"p{i}:search(query:"repo:{owner}/{name} author:{HANDLE} is:pr",type:ISSUE,first:1) {{ issueCount }}"#))
        }else{(String::new(),String::new())};
        Some(format!(r#"r{i}:repository(owner:"{owner}",name:"{name}") {{ visibility isPrivate isArchived nameWithOwner primaryLanguage {{ name }} stargazerCount {history} }} {prs}"#))
    }).collect()
}
fn merge(items: &mut [Entry], meta: &serde_json::Map<String, Value>) -> Result<()> {
    for (i, row) in items.iter_mut().enumerate() {
        let Some((owner, name)) = repository(&row.url) else {
            continue;
        };
        let m = meta
            .get(&format!("r{i}"))
            .context("missing repository response")?;
        ensure!(
            m["visibility"] == "PUBLIC" && m["isPrivate"] == false,
            "review visibility of {}",
            row.name
        );
        ensure!(
            m["nameWithOwner"]
                .as_str()
                .is_some_and(|s| s.eq_ignore_ascii_case(&format!("{owner}/{name}"))),
            "review renamed project {}",
            row.name
        );
        row.archived = m["isArchived"].as_bool().context("missing archive state")?;
        if let Some(lang) = m["primaryLanguage"]["name"]
            .as_str()
            .filter(|v| !v.is_empty())
        {
            row.tech = lang.to_owned()
        }
        if row.stars.is_some() {
            row.stars = Some(m["stargazerCount"].as_u64().context("missing stars")?)
        }
        if row.kind == Kind::Contributions {
            row.commits = m["defaultBranchRef"]["target"]["history"]["totalCount"].as_u64();
            row.prs = meta
                .get(&format!("p{i}"))
                .and_then(|v| v["issueCount"].as_u64());
            row.credits()?;
        }
    }
    Ok(())
}
pub fn refresh(site: &Site, check: bool) -> Result<()> {
    let mut original: Vec<Value> = site.read("projects")?;
    let mut items: Vec<Entry> = original
        .iter()
        .cloned()
        .map(serde_json::from_value)
        .collect::<serde_json::Result<_>>()?;
    let account = graphql(&format!(r#"user(login:"{HANDLE}") {{ id createdAt }}"#))?;
    let id = account["user"]["id"]
        .as_str()
        .context("missing GitHub user")?;
    let since = day(account["user"]["createdAt"]
        .as_str()
        .and_then(|s| s.get(..10))
        .context("missing account date")?)?;
    let cal = calendar(since, Utc::now().date_naive(), graphql)?;
    let fields = queries(&items, id);
    let mut metadata = serde_json::Map::new();
    for chunk in fields.chunks(10) {
        metadata.extend(
            graphql(&chunk.join("\n"))?
                .as_object()
                .context("invalid repository response")?
                .clone(),
        );
    }
    merge(&mut items, &metadata)?;
    // Only replace owner-selected fields, keeping editorial key order and copy intact.
    for (row, item) in original.iter_mut().zip(&items) {
        let next = serde_json::to_value(item)?;
        for k in ["archived", "tech", "stars", "commits", "prs"] {
            if row.get(k).is_some() {
                row[k] = next[k].clone();
            }
        }
    }
    let projects = serde_json::to_string_pretty(&original)? + "\n";
    Catalog::read(&projects)?;
    let calendar = serde_json::to_string(&cal)? + "\n";
    if !check {
        atomic(&site.data("projects"), projects)?;
        atomic(&site.data("calendar"), calendar)?;
    }
    println!(
        "Verified {} public repositories, {} days and {} months of GitHub activity.",
        fields.len(),
        cal.days.len(),
        cal.months.len()
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn full_intervals_through_february() {
        let batch = months(day("2023-12-17").unwrap(), day("2024-03-05").unwrap()).unwrap();
        assert_eq!(batch[2].2.to_string(), "2024-02-29");
        assert!(
            batch
                .windows(2)
                .all(|pair| pair[0].2.succ_opt() == Some(pair[1].1))
        );
        assert!(day("2024-02-30").is_err());
        let mut output = BTreeMap::new();
        let mut calls = 0;
        read_months(
            &batch,
            &mut |s| {
                calls += 1;
                assert!(!s.contains("repository") && !s.contains("message"));
                if s.contains("m1:") {
                    bail!("resource limit")
                }
                Ok(json!({"user":{"m0":{"commits":2,"private":7}}}))
            },
            &mut output,
        )
        .unwrap();
        assert_eq!((calls, output.len()), (7, 4));
        assert!(read_months(&batch, &mut |_| Ok(json!({"user":{}})), &mut output).is_err());
    }
    #[test]
    fn refuse_visibility_loss_renames_and_empty_history() {
        let mut rows = vec![
            Catalog::embedded().unwrap().group(Kind::Contributions)[0]
                .entry
                .clone(),
        ];
        let query = queries(&rows, "author");
        assert!(
            query[0].contains("author:samuelscheit is:pr")
                && query[0].contains("history(first:1,author:")
        );
        let mut meta = json!({"r0":{"visibility":"PUBLIC","isPrivate":false,"isArchived":false,"nameWithOwner":"WhiskeySockets/Baileys","primaryLanguage":{"name":"TypeScript"},"defaultBranchRef":{"target":{"history":{"totalCount":0}}}},"p0":{"issueCount":0}});
        assert!(merge(&mut rows, meta.as_object().unwrap()).is_err());
        meta["p0"]["issueCount"] = json!(5);
        merge(&mut rows, meta.as_object().unwrap()).unwrap();
        assert_eq!(rows[0].credits().unwrap().len(), 1);
        meta["r0"]["isPrivate"] = json!(true);
        assert!(merge(&mut rows, meta.as_object().unwrap()).is_err());
        meta["r0"]["isPrivate"] = json!(false);
        meta["r0"]["nameWithOwner"] = json!("another/project");
        assert!(merge(&mut rows, meta.as_object().unwrap()).is_err());
    }
    #[test]
    fn calendar_detects_holes_duplicates_and_invalid_days() {
        let start = day("2024-01-01").unwrap();
        let end = day("2024-01-02").unwrap();
        for dates in [
            vec!["2024-01-02"],
            vec!["2024-01-01", "2024-01-01"],
            vec!["2024-02-31"],
        ] {
            let result = calendar(start, end, |_| {
                let days: Vec<_> = dates
                    .iter()
                    .map(|&d| json!({"date":d,"contributionCount":3}))
                    .collect();
                Ok(
                    json!({"user":{"year2024":{"contributionCalendar":{"weeks":[{"contributionDays":days}]}},"m0":{"commits":1,"private":2}}}),
                )
            });
            assert!(result.is_err());
        }
    }
}
