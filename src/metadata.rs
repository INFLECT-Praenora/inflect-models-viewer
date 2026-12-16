//! A model's metadata, read from the SBML itself: the name, the notes, and
//! the annotation (creators, and links to the paper and to BioModels).
//!
//! Used by the `build_data` tool for every model in the store, and by the
//! page for a file opened from the reader's computer.

use crate::cache::ModelEntry;
use sbml_io::miriam;

/// Reads a model file, SBML or Antimony. Returns the SBML, and the Antimony
/// if that is what the file was.
pub fn read_source(text: &str) -> Result<(String, Option<String>), String> {
    let text = text.trim_start_matches('\u{feff}');
    if text.contains("<sbml") || text.contains(":sbml") {
        return Ok((text.to_string(), None));
    }
    if text.trim().is_empty() {
        return Err("The file is empty.".to_string());
    }
    if text.trim_start().starts_with('<') {
        return Err("The file is not SBML.".to_string());
    }
    let loaded = antimony::parse(text);
    if loaded.has_errors() {
        let problems: Vec<String> = loaded.diagnostics.iter().map(ToString::to_string).collect();
        return Err(format!(
            "The file is not SBML, and could not be read as Antimony:\n{}",
            problems.join("\n")
        ));
    }
    let xml = antimony::sbml::write_sbml(&loaded.document);
    Ok((xml, Some(text.to_string())))
}

/// The metadata and statistics of a model's SBML. What the file does not say
/// is left empty; a model without a name goes by its id in the store.
pub fn describe(id: &str, xml: &str) -> ModelEntry {
    let mut entry = ModelEntry {
        id: id.to_string(),
        name: id.to_string(),
        stats: crate::stats::summarize(xml),
        ..Default::default()
    };
    let Ok(read) = sbml_io::read(xml) else { return entry };
    let Some(model) = &read.document.model else { return entry };

    if let Some(name) = [&model.name, &model.id]
        .into_iter()
        .flatten()
        .map(|s| one_line(s))
        .find(|s| !s.is_empty())
    {
        entry.name = name;
    }
    if let Some(raw) = &model.meta.annotation {
        let annotation = miriam::read_annotation(raw, &read.document.namespaces);
        entry.creators = annotation.history.creators.iter().filter_map(creator).collect();
        for term in annotation.terms.iter().filter(|t| t.model) {
            for uri in &term.resources {
                match term.qualifier.as_str() {
                    "isDescribedBy" => {
                        fill(&mut entry.pubmed, pubmed_id(uri));
                        fill(&mut entry.doi, doi(uri));
                    }
                    "is" => fill(&mut entry.biomodels, biomodels_id(uri)),
                    _ => {}
                }
            }
        }
    }
    if let Some(raw) = &model.meta.notes {
        read_notes(raw, &mut entry);
    }
    entry.set_year();
    entry
}

fn fill(field: &mut String, value: Option<String>) {
    if field.is_empty()
        && let Some(value) = value
    {
        *field = value;
    }
}

/// A creator's name, or organization. Their email address is left out.
fn creator(c: &miriam::Creator) -> Option<String> {
    let name = [&c.given, &c.family]
        .into_iter()
        .flatten()
        .map(|s| one_line(s))
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let name = if name.is_empty() { one_line(c.organization.as_deref()?) } else { name };
    (!name.is_empty()).then_some(name)
}

/// What follows `key` and a `/` or `:` in a URI.
fn after<'a>(uri: &'a str, key: &str) -> Option<&'a str> {
    let at = uri.to_ascii_lowercase().find(key)? + key.len();
    uri[at..].strip_prefix(['/', ':'])
}

/// `http://identifiers.org/pubmed/123`, `https://identifiers.org/pubmed:123`,
/// `urn:miriam:pubmed:123`, `https://pubmed.ncbi.nlm.nih.gov/123/`.
fn pubmed_id(uri: &str) -> Option<String> {
    let id = after(uri, "pubmed").or_else(|| after(uri, "pubmed.ncbi.nlm.nih.gov"))?;
    let id = id.trim_end_matches('/');
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
}

/// `http://identifiers.org/doi/10.1/x`, `https://doi.org/10.1/x`, `urn:miriam:doi:10.1%2Fx`.
fn doi(uri: &str) -> Option<String> {
    let id = after(uri, "doi.org").or_else(|| after(uri, "doi"))?;
    let id = id.replace("%2F", "/").replace("%2f", "/");
    id.starts_with("10.").then_some(id)
}

/// The `BIOMD0000000012` in a URI.
fn biomodels_id(uri: &str) -> Option<String> {
    let id: String = uri[uri.find("BIOMD")?..]
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    (id.len() == 15).then_some(id)
}

/// The longest description kept from notes without BioModels' structure.
const PLAIN_NOTES: usize = 3000;

/// Reads the model's notes. BioModels marks the paper's title, authors,
/// journal and abstract with classes; other notes are kept as plain text.
fn read_notes(raw: &str, entry: &mut ModelEntry) {
    let wrapped = format!("<notes>{raw}</notes>");
    let Ok(doc) = roxmltree::Document::parse(&wrapped) else {
        // Such as an HTML entity XML does not know.
        entry.synopsis = shorten(&strip_tags(raw));
        return;
    };
    let class = |name: &str| {
        doc.descendants()
            .find(|n| n.attribute("class") == Some(name))
            .map(all_text)
            .unwrap_or_default()
    };
    entry.title = class("bibo:title");
    entry.journal = class("bibo:Journal");
    entry.authors = class("bibo:authorList")
        .split([',', ';'])
        .map(|a| a.trim().trim_end_matches('.').to_string())
        .filter(|a| !a.is_empty())
        .collect();
    let parts = [class("dc:description"), class("bibo:abstract")];
    entry.synopsis = parts.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n\n");
    if entry.synopsis.is_empty() {
        entry.synopsis = shorten(&all_text(doc.root()));
    }
}

/// The text in an element and everything inside it, on one line.
fn all_text(node: roxmltree::Node) -> String {
    let pieces: Vec<&str> = node.descendants().filter(|n| n.is_text()).filter_map(|n| n.text()).collect();
    one_line(&pieces.join(" "))
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_tags(raw: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in raw.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => {
                in_tag = false;
                out.push(' ');
            }
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    let out = out
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&");
    one_line(&out)
}

fn shorten(s: &str) -> String {
    match s.char_indices().nth(PLAIN_NOTES) {
        Some((end, _)) => format!("{}...", &s[..end]),
        None => s.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPRESSILATOR: &str = include_str!("../tests/data/repressilator.xml");

    #[test]
    fn reads_a_biomodels_file() {
        let e = describe("rep", REPRESSILATOR);
        assert_eq!(e.name, "Elowitz2000 - Repressilator");
        assert_eq!(e.title, "A synthetic oscillatory network of transcriptional regulators.");
        assert_eq!(e.authors, ["Elowitz MB", "Leibler S"]);
        assert_eq!(e.year, Some(2000));
        assert_eq!(e.pubmed, "10659856");
        assert_eq!(e.biomodels, "BIOMD0000000012");
        assert!(!e.creators.is_empty());
        assert!(!e.creators.iter().any(|c| c.contains('@')));
        assert!(e.synopsis.contains("repressilator"));
        assert!(!e.stats.unreadable);
    }

    fn model(inside: &str) -> String {
        format!(
            r#"<?xml version="1.0"?><sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"><model id="m">{inside}</model></sbml>"#
        )
    }

    #[test]
    fn files_that_say_little_or_cannot_be_read() {
        let e = describe("my model", &model(""));
        assert_eq!((e.name.as_str(), e.title.as_str()), ("m", ""));
        let e = describe("x", &model(r#"<notes><p xmlns="http://www.w3.org/1999/xhtml">A <b>sepsis</b> model.</p></notes>"#));
        assert_eq!(e.synopsis, "A sepsis model.");
        let e = describe("broken", "<sbml><model>");
        assert_eq!(e.name, "broken");
        assert!(e.stats.unreadable);
    }

    #[test]
    fn links() {
        for uri in [
            "http://identifiers.org/pubmed/123",
            "https://identifiers.org/pubmed:123",
            "urn:miriam:pubmed:123",
            "https://pubmed.ncbi.nlm.nih.gov/123/",
        ] {
            assert_eq!(pubmed_id(uri).as_deref(), Some("123"), "{uri}");
        }
        for uri in [
            "http://identifiers.org/doi/10.1/x",
            "https://doi.org/10.1/x",
            "urn:miriam:doi:10.1%2Fx",
        ] {
            assert_eq!(doi(uri).as_deref(), Some("10.1/x"), "{uri}");
        }
        assert_eq!(pubmed_id("http://identifiers.org/taxonomy/562"), None);
    }

    #[test]
    fn antimony_and_other_files() {
        let (xml, ant) = read_source("J1: S1 -> S2; k1*S1; S1 = 10; S2 = 0; k1 = 0.1").unwrap();
        assert!(xml.contains("<sbml") && ant.is_some());
        assert!(read_source("<html></html>").is_err());
        assert!(read_source("").is_err());
    }
}
