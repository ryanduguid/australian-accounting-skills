// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! In the directory build, keep each citation beside the fact it supports.
//! Only the listing carries the corresponding source addresses.

use super::{Files, MANIFEST};
use crate::{Result, source_content::sha256};
use fancy_regex::Regex;
use serde_json::Value;
use std::collections::BTreeMap;

pub(super) fn prepare(files: &mut Files) -> Result<()> {
    let mut staged = files.clone();
    index(&mut staged)?;
    *files = staged;
    Ok(())
}

fn index(files: &mut Files) -> Result<()> {
    let addresses = Regex::new(concat!(
        r"(?i)\b(?:https?://(?:[a-z0-9-]+\.)+(?:au|com|org|net|io|eu)\b",
        r#"(?:[/?#][^\s<>"\x60()\[\]]*)?|github\.com/ryanduguid/australian-accounting-skills"#,
        r"|(?:[a-z0-9-]+\.)+gov\.au\b|developer\.xero\.com\b)",
    ))?;
    let forbidden = Regex::new(concat!(
        r"(?i)://|//[a-z0-9]|www\.|\b(?:[a-z0-9-]+\.)+",
        r"(?:com|org|net|gov|edu|dev|app|test|example|invalid|xyz|info|online|site|biz|cloud|",
        r"(?!md|rs|pq|ts)[a-z]{2})\b|",
        r"\b(?:readme|changelog|homepage|documentationurl|privacypolicyurl|supporturl|",
        r"author\.url|repository[^a-z0-9]+field)\b|(?-i:(?:^|[^\w-])LICENSE\b)",
    ))?;
    let mut sources = BTreeMap::new();
    for (path, bytes) in files.iter_mut() {
        if matches!(path.as_str(), "README.md" | "CHANGELOG.md" | "LICENSE")
            || super::IMAGES.contains(&super::extension(path).as_str())
        {
            continue;
        }
        if path != MANIFEST {
            let text = std::str::from_utf8(bytes)?;
            let mut cited = cite(text, &addresses, &mut sources)?;
            if path == "NOTICE" {
                cited = cited.replace(
                    "Apache License, Version 2.0 (see LICENSE).",
                    "Apache License, Version 2.0.",
                );
            }
            *bytes = cited.into_bytes();
        }
        check(path, bytes, &forbidden)?;
    }
    if sources.is_empty() {
        return Ok(());
    }
    let readme = files
        .get_mut("README.md")
        .ok_or("missing directory README.md")?;
    readme.extend_from_slice(b"\n<details>\n<summary>Source index</summary>\n\n");
    for (id, address) in sources {
        let scheme = if address.contains("://") {
            ""
        } else {
            "https://"
        };
        readme.extend_from_slice(format!("- [Source {id}]({scheme}{address})\n").as_bytes());
    }
    readme.extend_from_slice(b"\n</details>\n");
    Ok(())
}

fn cite(text: &str, addresses: &Regex, sources: &mut BTreeMap<String, String>) -> Result<String> {
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    for found in addresses.find_iter(text) {
        let found = found?;
        let before = &text[from..found.start()];
        let rest = &text[found.end()..];
        // Inside explicit delimiters, punctuation belongs to the address.
        let delimited = [('"', '"'), ('<', '>'), ('(', ')'), ('[', ']'), ('`', '`')]
            .into_iter()
            .any(|(open, close)| before.ends_with(open) && rest.starts_with(close));
        let address = if delimited {
            found.as_str()
        } else {
            found.as_str().trim_end_matches(['.', ',', ';', ':'])
        };
        if rest.starts_with(['(', '['])
            || rest
                .strip_prefix(':')
                .is_some_and(|s| s.starts_with(|c: char| c.is_ascii_digit()))
            || rest
                .strip_prefix('.')
                .is_some_and(|s| s.starts_with(char::is_alphanumeric))
        {
            return Err(format!("cannot isolate source address {address}").into());
        }
        let id = &sha256(address.as_bytes())[..10];
        if let Some(previous) = sources.insert(id.to_owned(), address.to_owned())
            && previous != address
        {
            return Err(format!("duplicate source ID {id}").into());
        }
        from = found.start() + address.len();
        let after = &text[from..];
        if before.ends_with("](") && after.starts_with(')') {
            out.push_str(&before[..before.len() - 1]);
            out.push_str(&format!(" (Source {id})"));
            from += 1;
        } else if before.ends_with('<') && after.starts_with('>') {
            out.push_str(&before[..before.len() - 1]);
            out.push_str(&format!("Source {id}"));
            from += 1;
        } else {
            out.push_str(before);
            if let Some(name) = site_name(address) {
                let name = if before
                    .split_whitespace()
                    .next_back()
                    .is_some_and(|word| word.eq_ignore_ascii_case("the"))
                {
                    name.strip_prefix("the ").unwrap_or(name)
                } else {
                    name
                };
                out.push_str(&format!("{name} (Source {id})"));
            } else {
                out.push_str(&format!("Source {id}"));
            }
        }
    }
    out.push_str(&text[from..]);
    Ok(out)
}

// Keep the authority visible where its domain was the name in the sentence.
fn site_name(address: &str) -> Option<&'static str> {
    Some(match address {
        "github.com/ryanduguid/australian-accounting-skills" => "Australian Accounting Skills",
        "ato.gov.au" => "the ATO",
        "business.gov.au" => "the Australian Government business portal",
        "standards.aasb.gov.au" => "the AASB Pronouncements Web Portal",
        "legislation.gov.au" => "the Federal Register of Legislation",
        "legislation.nsw.gov.au" => "NSW legislation",
        "revenue.nsw.gov.au" => "Revenue NSW",
        "nt.gov.au" => "the Northern Territory Government",
        "developer.xero.com" => "Xero Developer",
        "www.judgments.fedcourt.gov.au" => "the Federal Court judgments site",
        "budget.gov.au" => "the Australian Government Budget site",
        "data.gov.au" => "the Australian Government data portal",
        "aph.gov.au" => "the Parliament of Australia",
        _ => return None,
    })
}

// After JSON validation, each colon outside a string marks one member.
// A map drops earlier duplicate keys, even inside arrays of objects.
fn members(json: &[u8]) -> usize {
    let mut bytes = json.iter();
    let mut quoted = false;
    let mut count = 0;
    while let Some(byte) = bytes.next() {
        match byte {
            b'\\' => {
                bytes.next();
            }
            b'"' => quoted = !quoted,
            b':' if !quoted => count += 1,
            _ => {}
        }
    }
    count
}

pub(super) fn check_keys(path: &str, bytes: &[u8], rendered: &[u8]) -> Result<()> {
    if members(bytes) != members(rendered) {
        return Err(format!("{path} contains duplicate JSON keys").into());
    }
    Ok(())
}

fn check(path: &str, bytes: &[u8], forbidden: &Regex) -> Result<()> {
    let decoded;
    let text = if super::extension(path) == "json" {
        let mut data: Value = serde_json::from_slice(bytes)?;
        let rendered = data.to_string();
        check_keys(path, bytes, rendered.as_bytes())?;
        if path == MANIFEST {
            let keys = data.as_object_mut().ok_or("invalid plugin.json")?;
            for field in [
                "homepage",
                "repository",
                "documentationUrl",
                "supportUrl",
                "privacyPolicyUrl",
            ] {
                if let Some(value) = keys.remove(field)
                    && !value.as_str().is_some_and(|s| {
                        s.starts_with("https://") && !s.contains(char::is_whitespace)
                    })
                {
                    return Err(format!("{path} has an invalid {field} link").into());
                }
            }
            decoded = data.to_string();
        } else {
            decoded = rendered;
        }
        &decoded
    } else {
        std::str::from_utf8(bytes)?
    };
    if let Some(found) = forbidden.find(text)? {
        return Err(format!(
            "{path} refers to a restricted address or field: {}",
            found.as_str()
        )
        .into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_source_keeps_one_id_in_markdown_and_json() -> Result<()> {
        let url = "https://www.ato.gov.au/a?x=2&y=3#section.";
        let mut files = Files::from([
            ("README.md".into(), b"Listing\n".to_vec()),
            (
                "skills/a/SKILL.md".into(),
                format!("Read [the Act]({url}). Check [notes](notes.md).").into_bytes(),
            ),
            (
                "skills/a/sources.json".into(),
                format!(r#"{{"url":"{url}","limitations":"Review required"}}"#).into_bytes(),
            ),
        ]);
        let id = format!("Source {}", &sha256(url.as_bytes())[..10]);
        let mut more = files.clone();
        more.insert(
            "commands/a.md".into(),
            b"See ato.gov.au. See business.gov.au: Register.".to_vec(),
        );
        prepare(&mut files)?;
        prepare(&mut more)?;
        assert_eq!(files["skills/a/SKILL.md"], more["skills/a/SKILL.md"]);
        assert_eq!(
            files["skills/a/SKILL.md"],
            format!("Read [the Act] ({id}). Check [notes](notes.md).").as_bytes()
        );
        let row: Value = serde_json::from_slice(&files["skills/a/sources.json"])?;
        assert_eq!(row["url"], id);
        assert_eq!(row["limitations"], "Review required");
        let listing = std::str::from_utf8(&files["README.md"])?;
        assert_eq!(listing.matches(&format!("- [{id}]({url})\n")).count(), 1);
        let bare_id = &sha256(b"ato.gov.au")[..10];
        let index = std::str::from_utf8(&more["README.md"])?;
        assert!(index.contains(&format!("- [Source {bare_id}](https://ato.gov.au)\n")));
        assert!(std::str::from_utf8(&more["commands/a.md"])?.contains("): Register."));
        Ok(())
    }

    #[test]
    fn bare_sources_keep_the_authority_without_repeating_the_article() -> Result<()> {
        let mut files = Files::from([
            ("README.md".into(), b"Listing\n".to_vec()),
            ("skills/a/SKILL.md".into(), b"Cite the legislation.gov.au compilation. Check the ato.gov.au rate. See ato.gov.au.".to_vec()),
        ]);
        prepare(&mut files)?;
        let cited = std::str::from_utf8(&files["skills/a/SKILL.md"])?;
        assert!(cited.starts_with("Cite the Federal Register of Legislation (Source "));
        assert!(cited.contains("Check the ATO (Source "));
        assert!(cited.contains("See the ATO (Source "));
        for (address, authority) in [
            (
                "github.com/ryanduguid/australian-accounting-skills",
                "Australian Accounting Skills",
            ),
            ("standards.aasb.gov.au", "AASB"),
            ("legislation.nsw.gov.au", "NSW legislation"),
            ("revenue.nsw.gov.au", "Revenue NSW"),
            ("nt.gov.au", "Northern Territory"),
            ("developer.xero.com", "Xero"),
            ("www.judgments.fedcourt.gov.au", "Federal Court"),
            ("budget.gov.au", "Budget"),
            ("data.gov.au", "data portal"),
            ("aph.gov.au", "Parliament"),
        ] {
            let mut standalone = Files::from([
                ("README.md".into(), b"Listing".to_vec()),
                ("commands/a.md".into(), address.as_bytes().to_vec()),
            ]);
            prepare(&mut standalone)?;
            assert!(std::str::from_utf8(&standalone["commands/a.md"])?.contains(authority));
            assert!(std::str::from_utf8(&standalone["README.md"])?.contains(address));
        }
        Ok(())
    }

    #[test]
    fn credits_survive_and_ambiguous_references_fail_without_partial_changes() -> Result<()> {
        let mut files = Files::from([
            ("README.md".into(), b"Listing".to_vec()),
            ("NOTICE".into(), b"Copyright 2026 Ryan Duguid (https://github.com/ryanduguid).\nApache License, Version 2.0 (see LICENSE).".to_vec()),
            ("SECURITY.md".into(), b"Report at <https://example.com/report>.".to_vec()),
        ]);
        for bad in [
            "https://example.com:8888",
            "https://example.com.test",
            "https://example.org/a(b)",
        ] {
            let mut extra = files.clone();
            extra.insert("skills/a/SKILL.md".into(), bad.as_bytes().to_vec());
            let original = extra.clone();
            assert!(prepare(&mut extra).is_err());
            assert_eq!(extra, original);
        }
        prepare(&mut files)?;
        let notice = std::str::from_utf8(&files["NOTICE"])?;
        assert!(notice.starts_with("Copyright 2026 Ryan Duguid (Source "));
        assert!(notice.ends_with("Apache License, Version 2.0."));
        let security = std::str::from_utf8(&files["SECURITY.md"])?;
        assert!(security.starts_with("Report at Source ") && security.ends_with('.'));
        let listing = std::str::from_utf8(&files["README.md"])?;
        assert!(listing.contains("https://example.com/report"));
        assert!(listing.contains("https://github.com/ryanduguid"));
        let mut sources =
            BTreeMap::from([(sha256(b"ato.gov.au")[..10].to_owned(), "other".into())]);
        assert!(cite("ato.gov.au", &Regex::new("ato[.]gov[.]au")?, &mut sources).is_err());
        Ok(())
    }

    #[test]
    fn only_the_listing_and_manifest_link_fields_keep_addresses() -> Result<()> {
        let mut files = Files::from([
            (
                MANIFEST.into(),
                br#"{"homepage":"https://example.com","name":"a"}"#.to_vec(),
            ),
            ("README.md".into(), b"See https://example.com".to_vec()),
            ("LICENSE".into(), b"http://apache.org/".to_vec()),
            ("NOTICE".into(), b"See PYTHON-LICENSE.txt.".to_vec()),
            ("icon.png".into(), vec![0x89, 0xff]),
        ]);
        let unchanged = files.clone();
        prepare(&mut files)?;
        assert_eq!(files, unchanged);
        for (path, data) in [
            (MANIFEST, r#"{"description":"https://example.org"}"#),
            (MANIFEST, r#"{"homepage":{"fake":"https://example.org"}}"#),
            ("commands/test.md", "Refer to README.md."),
            ("skills/b/SKILL.md", "Check the homepage field."),
            ("skills/b/SKILL.md", "See author.url."),
            ("skills/b/SKILL.md", "See the repository field."),
            ("skills/b/SKILL.md", "See the `repository` field."),
            ("skills/b/SKILL.md", "Read the **repository**\nfield."),
            ("skills/b/SKILL.md", "See `LICENSE`."),
            ("skills/b/SKILL.md", "See example.xyz."),
            ("skills/b/SKILL.md", "See //example.com/path"),
            ("skills/b/SKILL.md", "See www.example.test"),
            (
                "skills/b/sources.json",
                r#"{"title":"https:\/\/example.com"}"#,
            ),
        ] {
            let mut bad = unchanged.clone();
            bad.insert(path.to_owned(), data.as_bytes().to_vec());
            let before = bad.clone();
            let error = prepare(&mut bad).expect_err("unexpected address or indirection");
            assert!(error.to_string().contains(path), "{error}");
            assert_eq!(bad, before);
        }
        Ok(())
    }

    #[test]
    fn duplicate_keys_cannot_hide_an_address() -> Result<()> {
        let path = "skills/b/sources.json";
        for data in [
            r#"{"description":"https://example.org","description":"OK"}"#,
            r#"{"nested":[{"url":"example\u002eorg","\u0075rl":"OK"}]}"#,
        ] {
            let mut files = Files::from([
                ("README.md".into(), b"Listing".to_vec()),
                (path.into(), data.as_bytes().to_vec()),
            ]);
            let unchanged = files.clone();
            let error = prepare(&mut files).expect_err("duplicate key");
            assert!(error.to_string().contains("duplicate"), "{error}");
            assert_eq!(files, unchanged);
        }
        let literal = br#"{"quote":"a \"key\": value","time":"12:34","path":"a\\b","list":[{"a":1},{"a":2}]}"#;
        prepare(&mut Files::from([(path.into(), literal.to_vec())]))
    }
}
