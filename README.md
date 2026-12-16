# INFLECT Models Viewer

Search the models of the INFLECT project and look at a model's metadata,
statistics, Antimony and SBML. It runs entirely in the browser (Rust compiled
to WebAssembly with [Leptos](https://leptos.dev)):
https://inflect-praenora.github.io/inflect-models-viewer/

Adapted from
[BioModels Viewer](https://github.com/sys-bio/BioModelsViewer).

## Where the models come from

- **The [`models`](models) folder**: SBML files (`.xml`, `.sbml`) or Antimony
  files (`.ant`). To add a model, upload its file there; nothing else is needed
  and nothing is checked. Shown as "not validated".
- **[inflect-models-db](https://github.com/INFLECT-Praenora/inflect-models-db)**:
  models checked against their papers. Shown as "validated", with a Validation
  tab listing the results they have to reproduce.
- **Open file**: shows a file from your own computer. It is not uploaded.

## What is read from the SBML

| Shown | From |
|---|---|
| Name | the model's `name`, else its `id`, else the file name |
| Paper, authors, journal, description | the model's notes, when laid out as BioModels does (`bibo:title`, `bibo:authorList`, `bibo:Journal`, `dc:description`, `bibo:abstract`); other notes become the description |
| Model by | the creators in the annotation (email addresses are left out) |
| PubMed, DOI | `bqmodel:isDescribedBy` |
| BioModels | `bqmodel:is` |

If the notes do not give the paper but there is a PubMed id or DOI,
`build_data --lookup` gets the title, authors and journal from PubMed or
Crossref. A file that cannot be read is listed with its error.

## Building

Needs Rust, the `wasm32-unknown-unknown` target and [Trunk](https://trunkrs.dev).
Make the data first, then build or serve the page:

```
git clone https://github.com/INFLECT-Praenora/inflect-models-db ../inflect-models-db
cargo run --release --bin build_data -- --store models --db ../inflect-models-db --lookup --out data
trunk serve --open        # development server with reload
trunk build --release     # into dist/
cargo test                # unit tests (native)
```

`--store` and `--db` can each be left out. Run `build_data` again after adding
a model. To check that a folder of SBML files loads without a panic (which
would stop the page):

```
MODELS_DIR=path/to/sbml cargo test corpus -- --ignored --nocapture
```

## Deployment

Pushing to `main`, which includes uploading a model, runs
`.github/workflows/deploy.yml`: it tests, makes the data, builds the page and
publishes it to GitHub Pages. It also runs daily, for models added to
inflect-models-db.
