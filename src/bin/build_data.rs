//! Writes the files the page reads:
//!
//! ```text
//! cargo run --release --bin build_data -- --store <folder> --db <inflect-models-db> --out data
//! ```
//!
//! - `--store`: a folder of models, SBML (`.xml`, `.sbml`) or Antimony
//!   (`.ant`), in subfolders or not. Their metadata is read from the files.
//!   A file that cannot be read is listed with its error; it stops nothing.
//! - `--db`: a copy of INFLECT-Praenora/inflect-models-db, whose models are
//!   described by a `card.yaml` and are marked as validated.
//! - `--lookup`: for a model that names its paper only by a PubMed id or DOI,
//!   ask PubMed or Crossref for the title, authors and journal.
//!
//! - `--network`: a folder of networks, such as `networks`: its
//!   `connections` folder holds one connection file per paper, joined to the
//!   validated models by DOI and drawn in the Network tab. `--network-url` is where
//!   its `connections` folder can be read on the web, for a link to each
//!   file.
//!
//! `--store`, `--db` or both. The output is `index.json`, and the models,
//! figures and networks in `files/`.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use inflect_models_viewer::cache::*;
use inflect_models_viewer::metadata::{describe, read_source};
use inflect_models_viewer::network::Network;
use serde::Deserialize;
use serde_yaml_ng::Value;

const DB_MODELS: &str = "inflect_models_db/models";

fn main() {
    let (mut store, mut db, mut out, mut lookup) = (None, None, PathBuf::from("data"), false);
    let (mut network, mut network_url) = (None, String::new());
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut folder = || PathBuf::from(args.next().unwrap_or_else(|| stop(&format!("{arg} needs a folder"))));
        match arg.as_str() {
            "--store" => store = Some(folder()),
            "--db" => db = Some(folder()),
            "--out" => out = folder(),
            "--network" => network = Some(folder()),
            "--network-url" => network_url = folder().to_string_lossy().trim_end_matches('/').to_string(),
            "--lookup" => lookup = true,
            _ => stop(
                "usage: build_data [--store <folder>] [--db <inflect-models-db>] \
                 [--network <demo/network> [--network-url <url>]] [--lookup] [--out data]",
            ),
        }
    }
    if store.is_none() && db.is_none() {
        stop("nothing to read: give --store, --db or both");
    }
    let mut output = Output { folder: out.join("files"), used: HashSet::new() };
    std::fs::create_dir_all(&output.folder).unwrap_or_else(|e| stop(&format!("{}: {e}", output.folder.display())));

    let mut models = Vec::new();
    if let Some(db) = &db {
        models.extend(read_db(db, &mut output));
    }
    if let Some(store) = &store {
        models.extend(read_store(store, &mut output));
    }
    if let Some(network) = &network {
        attach_networks(network, &network_url, &mut models, &mut output);
    }
    if lookup {
        models.iter_mut().for_each(look_up_paper);
    }
    for m in &models {
        println!("  {}{}", m.id, if m.stats.unreadable { "  (cannot be read)" } else { "" });
    }
    println!("{} models", models.len());
    let json = serde_json::to_string(&Index { models }).expect("serialize");
    write(&out.join("index.json"), json.as_bytes());
}

fn stop(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(1);
}

fn write(path: &Path, bytes: &[u8]) {
    std::fs::write(path, bytes).unwrap_or_else(|e| stop(&format!("cannot write {}: {e}", path.display())));
}

/// The folder of model files, with names that are safe in a web address.
struct Output {
    folder: PathBuf,
    used: HashSet<String>,
}

impl Output {
    fn save(&mut self, name: &str, bytes: &[u8]) -> String {
        let safe: String = name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-') { c } else { '_' })
            .collect();
        let mut file = safe.clone();
        let mut n = 2;
        while !self.used.insert(file.to_lowercase()) {
            file = format!("{n}_{safe}");
            n += 1;
        }
        write(&self.folder.join(&file), bytes);
        file
    }
}

// ---------------------------------------------------------------- the store

fn read_store(store: &Path, output: &mut Output) -> Vec<ModelEntry> {
    let mut files = Vec::new();
    find_models(store, &mut files);
    files.sort();
    let mut ids = HashSet::new();
    files
        .iter()
        .map(|path| {
            let within = path.strip_prefix(store).unwrap().to_string_lossy().replace('\\', "/");
            let stem = within.rsplit_once('.').map_or(within.as_str(), |(s, _)| s).to_string();
            // Two files that differ only in their extension keep it.
            let id = if ids.insert(stem.clone()) { stem } else { within };
            let bytes = std::fs::read(path).unwrap_or_default();
            let text = String::from_utf8_lossy(&bytes).into_owned();
            let (xml, antimony) = match read_source(&text) {
                Ok(read) => read,
                // Kept as it is: the page says what is wrong with it.
                Err(e) => {
                    eprintln!("{}: {e}", path.display());
                    (text, None)
                }
            };
            // A panic in the reader must not stop the others.
            let mut entry = std::panic::catch_unwind(|| describe(&id, &xml)).unwrap_or_else(|_| {
                let mut e = ModelEntry { id: id.clone(), name: id.clone(), ..Default::default() };
                e.stats.unreadable = true;
                e
            });
            entry.file = output.save(&format!("{id}.xml"), xml.as_bytes());
            entry.antimony = antimony.map(|a| output.save(&format!("{id}.ant"), a.as_bytes()));
            entry
        })
        .collect()
}

fn find_models(folder: &Path, files: &mut Vec<PathBuf>) {
    let listing = std::fs::read_dir(folder).unwrap_or_else(|e| stop(&format!("{}: {e}", folder.display())));
    for path in listing.filter_map(|e| e.ok().map(|e| e.path())) {
        if path.is_dir() {
            find_models(&path, files);
        } else if path
            .extension()
            .and_then(|x| x.to_str())
            .is_some_and(|x| ["xml", "sbml", "ant"].contains(&x.to_lowercase().as_str()))
        {
            files.push(path);
        }
    }
}

// -------------------------------------------------------- inflect-models-db

#[derive(Deserialize)]
struct Card {
    title: Option<String>,
    #[serde(default)]
    source: BTreeMap<String, Value>,
    model: CardModel,
    validation: CardValidation,
    #[serde(default)]
    figures: Vec<CardFigure>,
}

#[derive(Deserialize)]
struct CardModel {
    file: String,
    #[serde(default)]
    species: Vec<String>,
    #[serde(default)]
    state_meaning: BTreeMap<String, String>,
    #[serde(default)]
    provenance: String,
}

#[derive(Deserialize)]
struct CardValidation {
    #[serde(default)]
    description: String,
    time: CardTime,
    #[serde(default)]
    scenarios: Vec<CardScenario>,
    threshold: Option<CardThreshold>,
    steady_state: Option<CardSteady>,
    oracle: Option<CardOracle>,
}

#[derive(Deserialize)]
struct CardTime {
    start: f64,
    end: f64,
    #[serde(default)]
    units: String,
}

#[derive(Deserialize)]
struct CardScenario {
    name: String,
    #[serde(default)]
    description: String,
    initials: BTreeMap<String, f64>,
    expect: BTreeMap<String, CardTarget>,
}

#[derive(Deserialize)]
struct CardTarget {
    target: f64,
    tol: f64,
}

#[derive(Deserialize)]
struct CardThreshold {
    variable: String,
    between: [f64; 2],
    classify_by: CardClassify,
}

#[derive(Deserialize)]
struct CardClassify {
    variable: String,
    healthy_below: f64,
}

#[derive(Deserialize)]
struct CardSteady {
    rel_change_below: Option<f64>,
}

#[derive(Deserialize)]
struct CardOracle {
    file: String,
    nrmse_below: f64,
}

#[derive(Deserialize)]
struct CardFigure {
    file: String,
    #[serde(default)]
    caption: String,
}

fn read_db(db: &Path, output: &mut Output) -> Vec<ModelEntry> {
    let root = db.join(DB_MODELS);
    let mut folders: Vec<PathBuf> = std::fs::read_dir(&root)
        .unwrap_or_else(|e| stop(&format!("{}: {e}", root.display())))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join("card.yaml").is_file())
        .collect();
    folders.sort();
    folders
        .iter()
        .filter_map(|folder| {
            read_card(folder, output)
                .map_err(|e| eprintln!("{}: left out: {e}", folder.display()))
                .ok()
        })
        .collect()
}

/// A file named by a card, which must be inside the model's folder.
fn card_file(folder: &Path, name: &str) -> Result<Vec<u8>, String> {
    let resolve = |p: &Path| p.canonicalize().map_err(|e| format!("{name}: {e}"));
    let path = resolve(&folder.join(name))?;
    if !path.starts_with(resolve(folder)?) {
        return Err(format!("{name} is outside the model's folder"));
    }
    std::fs::read(path).map_err(|e| format!("{name}: {e}"))
}

fn read_card(folder: &Path, output: &mut Output) -> Result<ModelEntry, String> {
    let id = folder.file_name().unwrap().to_string_lossy().into_owned();
    let yaml = String::from_utf8(card_file(folder, "card.yaml")?).map_err(|e| e.to_string())?;
    let card: Card = serde_yaml_ng::from_str(&yaml).map_err(|e| format!("card.yaml: {e}"))?;
    let source = String::from_utf8(card_file(folder, &card.model.file)?).map_err(|e| e.to_string())?;
    let (xml, antimony) = read_source(&source)?;

    let field = |name: &str| match card.source.get(name) {
        Some(Value::String(s)) => one_line(s),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    };
    let authors = match card.source.get("authors") {
        Some(Value::Sequence(list)) => list.iter().filter_map(|v| v.as_str()).map(one_line).collect(),
        _ => {
            let all = field("authors");
            let separator = if all.contains(';') { ';' } else { ',' };
            all.split(separator).map(|a| a.trim().to_string()).filter(|a| !a.is_empty()).collect()
        }
    };
    let species = &card.model.species;
    let order = |id: &String| species.iter().position(|s| s == id).unwrap_or(usize::MAX);
    let v = &card.validation;
    let validation = Validation {
        description: one_line(&v.description),
        start: v.time.start,
        end: v.time.end,
        units: v.time.units.clone(),
        scenarios: v
            .scenarios
            .iter()
            .map(|s| {
                let mut initials: Vec<Initial> =
                    s.initials.iter().map(|(id, &value)| Initial { id: id.clone(), value }).collect();
                initials.sort_by_key(|i| order(&i.id));
                let mut expect: Vec<Expected> = s
                    .expect
                    .iter()
                    .map(|(id, t)| Expected { id: id.clone(), target: t.target, tol: t.tol })
                    .collect();
                expect.sort_by_key(|e| order(&e.id));
                Scenario { name: s.name.clone(), description: one_line(&s.description), initials, expect }
            })
            .collect(),
        threshold: v.threshold.as_ref().map(|t| Threshold {
            variable: t.variable.clone(),
            low: t.between[0],
            high: t.between[1],
            readout: t.classify_by.variable.clone(),
            healthy_below: t.classify_by.healthy_below,
        }),
        rel_change_below: v.steady_state.as_ref().and_then(|s| s.rel_change_below),
        oracle: v.oracle.as_ref().map(|o| Oracle { file: o.file.clone(), nrmse_below: o.nrmse_below }),
    };
    let mut figures = Vec::new();
    for f in &card.figures {
        let bytes = card_file(folder, &f.file)?;
        let name = format!("{id}-{}", f.file.rsplit('/').next().unwrap());
        figures.push(Figure { file: output.save(&name, &bytes), caption: one_line(&f.caption) });
    }
    let mut entry = ModelEntry {
        origin: Origin::Validated,
        name: card.title.as_deref().map(one_line).unwrap_or_else(|| id.clone()),
        title: field("title"),
        authors,
        journal: citation(&field("journal"), &field("year"), &field("volume"), &field("pages")),
        doi: field("doi"),
        pubmed: field("pubmed"),
        biomodels: field("biomodels"),
        synopsis: validation.description.clone(),
        provenance: one_line(&card.model.provenance),
        states: species
            .iter()
            .map(|s| StateVariable {
                id: s.clone(),
                meaning: card.model.state_meaning.get(s).cloned().unwrap_or_default(),
            })
            .collect(),
        folder_url: format!("{DATABASE}/tree/main/{DB_MODELS}/{id}"),
        validation: Some(validation),
        figures,
        file: output.save(&format!("{id}.xml"), xml.as_bytes()),
        antimony: antimony.map(|a| output.save(&format!("{id}.ant"), a.as_bytes())),
        ..describe(&id, &xml)
    };
    entry.set_year();
    Ok(entry)
}

// ------------------------------------------------------ the network demo

/// A DOI as written in a card or a connection file, for comparing.
fn doi_key(doi: &str) -> String {
    let doi = doi.trim().to_lowercase();
    let doi = doi.strip_prefix("https://doi.org/").or_else(|| doi.strip_prefix("doi:")).unwrap_or(&doi);
    doi.to_string()
}

/// Reads one connection file, and keeps only the connections that can be
/// drawn. `keep` is the start of the `detail` of the connections to keep, for
/// a paper that also holds a model this database does not.
fn read_connections(path: &Path, keep: &BTreeMap<String, String>) -> Result<(String, Network), String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let value: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("not valid JSON: {e}"))?;
    let doi = doi_key(value.get("doi").and_then(|d| d.as_str()).unwrap_or_default());
    if doi.is_empty() {
        return Err("no doi".into());
    }
    let mut net: Network = serde_json::from_value(value).map_err(|e| e.to_string())?;
    if let Some(prefix) = keep.get(&doi) {
        // Leave out the other model's connections, and the nodes only they used.
        let used = |edges: &[inflect_models_viewer::network::Edge], id: &str| {
            edges.iter().any(|e| e.source == id || e.target == id)
        };
        let before = net.edges.clone();
        net.edges.retain(|e| e.detail.starts_with(prefix.as_str()));
        let after = net.edges.clone();
        net.nodes.retain(|n| used(&after, &n.id) || !used(&before, &n.id));
    }
    let ids: HashSet<&str> = net.nodes.iter().map(|n| n.id.as_str()).collect();
    let (known, unknown): (Vec<_>, Vec<_>) =
        net.edges.iter().cloned().partition(|e| ids.contains(e.source.as_str()) && ids.contains(e.target.as_str()));
    for e in &unknown {
        eprintln!("{}: connection {} -> {} names a node that is not listed; left out", path.display(), e.source, e.target);
    }
    net.edges = known;
    Ok((doi, net))
}

/// Joins the connection files in `folder/connections` to the validated
/// models by DOI, and saves each model's network beside it.
fn attach_networks(folder: &Path, url: &str, models: &mut [ModelEntry], output: &mut Output) {
    let config: serde_json::Value = std::fs::read_to_string(folder.join("network_config.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let keep: BTreeMap<String, String> = config
        .get("edge_filter")
        .and_then(|f| f.as_object())
        .map(|f| {
            f.iter()
                .filter(|(k, _)| !k.starts_with('_'))
                .filter_map(|(k, v)| Some((doi_key(k), v.as_str()?.to_string())))
                .collect()
        })
        .unwrap_or_default();

    let connections = folder.join("connections");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&connections)
        .unwrap_or_else(|e| stop(&format!("{}: {e}", connections.display())))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    let mut networks = BTreeMap::new();
    for path in &files {
        match read_connections(path, &keep) {
            Ok((doi, mut net)) => {
                let name = path.file_name().unwrap().to_string_lossy();
                if !url.is_empty() {
                    net.source_url = format!("{url}/{name}");
                }
                networks.insert(doi, net);
            }
            Err(e) => eprintln!("{}: left out: {e}", path.display()),
        }
    }

    let mut used = HashSet::new();
    for m in models.iter_mut().filter(|m| m.origin == Origin::Validated) {
        let doi = doi_key(&m.doi);
        match networks.get(&doi) {
            Some(net) => {
                let json = serde_json::to_string(net).expect("serialize");
                m.network = output.save(&format!("{}-network.json", m.id), json.as_bytes());
                used.insert(doi);
            }
            None => println!("  no network for {}", m.id),
        }
    }
    for doi in networks.keys().filter(|d| !used.contains(*d)) {
        println!("  network {doi} matches no model");
    }
    println!("{} networks for {} models", used.len(), models.iter().filter(|m| !m.network.is_empty()).count());
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `J Theor Biol 2006; 242(1):220-236`, as BioModels writes it.
fn citation(journal: &str, year: &str, volume: &str, pages: &str) -> String {
    let mut out = [journal, year].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" ");
    if !volume.is_empty() {
        out += &format!("; {volume}");
    }
    if !pages.is_empty() {
        out += &format!(":{pages}");
    }
    out
}

// ---------------------------------------------------------- paper look-up

/// Fills in the paper of a model that gives only its PubMed id or DOI. If
/// the service does not answer, the model is listed without it.
fn look_up_paper(entry: &mut ModelEntry) {
    if !entry.title.is_empty() {
        return;
    }
    let found = if !entry.pubmed.is_empty() {
        pubmed(&entry.pubmed)
    } else if !entry.doi.is_empty() {
        crossref(&entry.doi)
    } else {
        return;
    };
    match found {
        Ok((title, authors, journal)) => {
            entry.title = title;
            entry.authors = authors;
            entry.journal = journal;
            entry.set_year();
        }
        Err(e) => eprintln!("{}: the paper could not be looked up: {e}", entry.id),
    }
}

type Paper = (String, Vec<String>, String);

fn get_json(url: &str) -> Result<serde_json::Value, String> {
    // Both services ask for a few requests a second at most.
    std::thread::sleep(std::time::Duration::from_millis(400));
    ureq::get(url)
        .timeout(std::time::Duration::from_secs(20))
        .call()
        .map_err(|e| e.to_string())?
        .into_json()
        .map_err(|e| e.to_string())
}

fn pubmed(id: &str) -> Result<Paper, String> {
    let json = get_json(&format!(
        "https://eutils.ncbi.nlm.nih.gov/entrez/eutils/esummary.fcgi?db=pubmed&retmode=json&id={id}"
    ))?;
    let paper = &json["result"][id];
    let text = |key: &str| paper[key].as_str().unwrap_or_default().to_string();
    if text("title").is_empty() {
        return Err(format!("PubMed has no paper {id}"));
    }
    let authors = paper["authors"].as_array().into_iter().flatten();
    let year: String = text("pubdate").chars().take(4).collect();
    let volume = match (text("volume"), text("issue")) {
        (v, i) if i.is_empty() => v,
        (v, i) => format!("{v}({i})"),
    };
    Ok((
        text("title"),
        authors.filter_map(|a| a["name"].as_str()).map(str::to_string).collect(),
        citation(&text("source"), &year, &volume, &text("pages")),
    ))
}

fn crossref(doi: &str) -> Result<Paper, String> {
    let encoded: String = doi
        .bytes()
        .map(|b| match b {
            b if b.is_ascii_alphanumeric() || b"-._~".contains(&b) => (b as char).to_string(),
            b => format!("%{b:02X}"),
        })
        .collect();
    let json = get_json(&format!("https://api.crossref.org/works/{encoded}"))?;
    let paper = &json["message"];
    let first = |key: &str| paper[key][0].as_str().unwrap_or_default().to_string();
    let text = |key: &str| paper[key].as_str().unwrap_or_default().to_string();
    if first("title").is_empty() {
        return Err(format!("Crossref has no title for {doi}"));
    }
    let name = |a: &serde_json::Value| {
        let parts = [a["given"].as_str(), a["family"].as_str()];
        parts.into_iter().flatten().collect::<Vec<_>>().join(" ")
    };
    let year = paper["issued"]["date-parts"][0][0].as_i64().map(|y| y.to_string()).unwrap_or_default();
    Ok((
        first("title"),
        paper["author"].as_array().into_iter().flatten().map(name).collect(),
        citation(&first("container-title"), &year, &text("volume"), &text("page")),
    ))
}
