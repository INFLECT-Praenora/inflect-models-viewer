# INFLECT Models Viewer

A website for finding and looking at the models of the INFLECT project:

**https://inflect-praenora.github.io/inflect-models-viewer/**

For each model it shows the paper, the authors, a description, statistics, and
the model itself as Antimony and SBML. There is nothing to install.

- [Using the viewer](#using-the-viewer)
- [Adding a model](#adding-a-model)
- [Putting metadata in the SBML](#putting-metadata-in-the-sbml)
- [Validated and not validated](#validated-and-not-validated)
- [If something goes wrong](#if-something-goes-wrong)
- [How it works](#how-it-works)
- [For developers](#for-developers)

## Using the viewer

Pick a model from the list on the left, or type in the search box.

| Search | Finds models that... |
|---|---|
| `sepsis inflammation` | contain every word, in any field |
| `"tissue damage"` | contain the exact phrase |
| `author:reynolds` | have a matching author, or person who made the model |
| `journal:biology` | appeared in a matching journal |
| `title:...`, `name:...` | match in the paper's title, or the model's name |
| `year:2006`, `year:2000-2010`, `year:>2015` | are from that year or range |
| `-calcium` | do not contain the word |
| `sepsis or inflammation` | match either side of `or` |
| `BIOMD714` | have that BioModels number |

The boxes above the list narrow it further: validated models only, no
assignment rules, no events, or a range for the number of parameters.

Each model has these tabs:

- **Validation** (validated models only): the published results the model has
  to reproduce.
- **Statistics**: the kind of model, and how many species, reactions,
  parameters, rules and so on it has.
- **Network**: which species changes which, drawn as balls and sticks. An
  arrow means the source increases the target, a bar that it decreases it, a
  dashed line that one becomes the other, and a line ending in a circle that
  it acts either way. Validated models have a network written by hand from
  their paper; every model, including a file you open, also has one worked out
  from its SBML (see [Networks](#networks)).
  Point at a species or a connection to see what it is, the model term that
  encodes it and where in the paper that term is written; click to keep it,
  and drag a species to move it. Type in **Find a species** to pick out the
  species whose name or symbol matches (case and punctuation are ignored, so
  `il6` finds IL-6), with their connections; Enter shows the first, Escape
  clears. The same network is listed as tables below the picture.
- **Antimony** and **SBML**: the model itself, with **Save** and **Copy**
  buttons. **Save** downloads what is shown as `<model id>.ant` or
  `<model id>.xml`, or `<model id>-rewritten...` when rewrite options are
  ticked.

To share a model, copy the address from your browser while it is open.

**Open file** shows an SBML or Antimony file from your own computer, without
adding it to the website. The file is not uploaded.

## Adding a model

You need a GitHub account with write access to this repository. If you do not
have it, ask one of the INFLECT-Praenora organization's owners.

> **Everything you add is public**, including any names and email addresses
> inside the file. Do not add a model that has to stay private.

1. Try the file first: open it in the viewer with **Open file**, and check that
   the name, description and model look right.
2. Go to the [`models`](models) folder.
3. Choose **Add file > Upload files** and drag your file in.
4. Click **Commit changes**.

The website updates itself, usually within several minutes. Reload the page to
see the model.

**Which files:** SBML (`.xml` or `.sbml`) or Antimony (`.ant`). You can add
several at once, and use subfolders.

**File names:** the name without its extension becomes the model's id, which is
used in its web address. Choose something short and clear such as
`smith-2024-cytokine.xml`, and avoid renaming it later, because that breaks
links people have shared.

**To update a model**, upload a file with the same name. **To remove one**, open
its file on GitHub and choose **Delete file** from the **...** menu.

## Putting metadata in the SBML

There is no form to fill in: what the viewer shows comes from inside the SBML.
All of it is optional, and a model with none is still listed.

| Shown | Read from |
|---|---|
| Name | the model's `name`; if it has none, its `id`; if it has neither, the file name |
| Description | the model's notes |
| Paper, Authors, Journal | the notes, if marked as BioModels does (see below); otherwise looked up from the PubMed id or DOI |
| PubMed and DOI links | the annotation, `bqmodel:isDescribedBy` |
| BioModels link | the annotation, `bqmodel:is` |
| Model by | the creators in the annotation (their email addresses are not shown) |

The easiest way to credit a paper is to give its PubMed id or DOI. The title,
authors and journal are then looked up when the website is built, so they do
not appear yet when you try the file with **Open file**. This is enough:

```xml
<model id="my_model" name="Smith2024 - Cytokine response" metaid="meta_model">
  <notes>
    <p xmlns="http://www.w3.org/1999/xhtml">What the model describes.</p>
  </notes>
  <annotation>
    <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
             xmlns:bqmodel="http://biomodels.net/model-qualifiers/">
      <rdf:Description rdf:about="#meta_model">
        <bqmodel:isDescribedBy>
          <rdf:Bag>
            <rdf:li rdf:resource="https://identifiers.org/pubmed:16584750"/>
          </rdf:Bag>
        </bqmodel:isDescribedBy>
      </rdf:Description>
    </rdf:RDF>
  </annotation>
  ...
</model>
```

Replace the PubMed id with your paper's. `rdf:about` should be `#` followed by
the model's `metaid`. For a DOI, use an address such as
`https://doi.org/10.1016/j.jtbi.2006.02.016` as the resource.

Files from [BioModels](https://www.ebi.ac.uk/biomodels/) already hold all of
this. They mark the parts of their notes with classes, which you can also use:
`dc:description`, `bibo:title`, `bibo:authorList`, `bibo:Journal` and
`bibo:abstract`.

## Validated and not validated

Models come from two places, and a label beside each name says which:

- **Not validated**: from the [`models`](models) folder here. Nothing checks
  these models. The label does not mean that something is wrong with them.
- **Validated**: from
  [inflect-models-db](https://github.com/INFLECT-Praenora/inflect-models-db),
  where a model from a published paper is accepted only if it reproduces the
  paper's results. To add one, follow
  [that project's instructions](https://github.com/INFLECT-Praenora/inflect-models-db/blob/main/CONTRIBUTING.md).
  New ones appear here after the daily rebuild.

## Networks

There are two kinds of network, and a model with both has a switch between
them.

**From the paper.** The Network tab draws the connection files in the
[`networks`](networks) folder: one file per paper, written by hand from the paper's equations, that
lists the model's species and which changes which. They are not derived from
the SBML, so check a connection against the term and page it names. A file is
joined to a validated model by its DOI, so the two models of one paper share
one network.

The files are copies from the INFLECT network demo by Michael Getz, kept here
so that the website does not depend on a personal repository.
[`networks/README.md`](networks/README.md) says where they come from and how to
add or correct one.

**From the SBML (automatic).** Every model that can be read also has a network
worked out by the page from its reactions and rules. It is shown for models
with no hand-written network, so a model added to either place gets one
without any extra work:

- The balls are the model's species, and the variables its rate rules set.
  Constant parameters are not drawn; a parameter set by an assignment rule is
  followed through to what its rule reads.
- A reaction draws a "becomes" line from each species it uses up to each it
  makes, and a line from every other species in its rate law to what it makes
  (or, for a reaction that only removes, to what it removes).
- A rate or assignment rule draws a line from each species in its formula to
  the variable it sets.
- The sign is found by evaluating the formula at a dozen sample points around
  the model's starting values: it is "increases" or "decreases" when the
  formula always moves the same way, "either way" when it changes direction,
  and "affects" when no change is seen (for example, a term switched off by an
  event).
- A species' effect on itself, such as decay, is not drawn.

The names are the model's own (`Nstar`, `C_A`), there are no references to the
paper, and nothing has been checked by a person, which the page says.

## If something goes wrong

| Problem | What to do |
|---|---|
| The model does not appear | Wait several minutes and reload the page. Then look at the [Actions](https://github.com/INFLECT-Praenora/inflect-models-viewer/actions) tab: yellow means the update is still running, and red means it failed. After a failure the website stays as it was. |
| The model is listed, but shows an error | The file could not be read. The message says why. Correct the file and upload it again with the same name. |
| The name is something like `model1` | That is the `name` or `id` inside the SBML. Change it there. |
| The paper is missing | Check that the annotation has a PubMed id or DOI, as in the example above. If it does, the look-up may have failed; it is tried again at the next update. |
| New validated models do not appear | GitHub may pause the daily rebuild if the repository is inactive for about two months. Turn it back on in the Actions tab. |

To update the website by hand, open the Actions tab, choose **Deploy to GitHub
Pages**, then **Run workflow**.

## How it works

```
models/ (this repository) ----+
inflect-models-db ------------+--> build_data --> data/ --> website
networks/ (this repository) --+
```

Any change to the `main` branch, including an uploaded model, starts
[a GitHub Actions workflow](.github/workflows/deploy.yml). It also runs once a
day. The workflow:

1. runs the tests;
2. runs the `build_data` tool, which reads every model, takes out its metadata
   and statistics, looks up papers in PubMed or Crossref where needed, converts
   Antimony files to SBML, joins the networks to their models, and writes it
   all to `data/`;
3. builds the page and publishes it with GitHub Pages.

The page has no server program behind it. It downloads the list of models once
and searches it in the browser, and downloads a model when you select it.

## For developers

The viewer is written in Rust with [Leptos](https://leptos.dev) and compiled to
WebAssembly. You need [Rust](https://rustup.rs), the `wasm32-unknown-unknown`
target and [Trunk](https://trunkrs.dev):

```
rustup target add wasm32-unknown-unknown
cargo install trunk
```

To run it on your own computer, make the data first and then serve the page:

```
git clone https://github.com/INFLECT-Praenora/inflect-models-viewer
git clone https://github.com/INFLECT-Praenora/inflect-models-db
cd inflect-models-viewer
cargo run --release --bin build_data -- --store models --db ../inflect-models-db --network networks --lookup --out data
trunk serve --open
```

Run `build_data` again after changing a model. Leave out `--db` to show only
the models here, `--network` to leave out the networks, and `--lookup` to work
offline.

| File | What it does |
|---|---|
| `src/app.rs` | the page: list, filters, tabs, About box |
| `src/search.rs` | the search |
| `src/metadata.rs` | reads the metadata from an SBML file |
| `src/stats.rs` | the statistics |
| `src/network.rs` | the network files' format, and the layout of the drawing |
| `src/derive.rs` | the network worked out from a model's SBML |
| `src/network_view.rs` | the Network tab |
| `src/transform.rs` | the rewrite options above the Antimony and SBML |
| `src/antimony.rs` | tidies the Antimony converted from SBML |
| `src/cache.rs` | the model index: its format, and downloading it |
| `src/bin/build_data.rs` | the tool that makes `data/` |
| `style.css`, `index.html` | the look, and the page that loads the program |

`cargo test` runs the tests. To check that a folder of SBML files loads without
crashing the page, set the environment variable `MODELS_DIR` to the folder and
run `cargo test corpus -- --ignored --nocapture`.

Reading SBML and converting to and from Antimony is done by
[sys-bio/ModelChecker](https://github.com/sys-bio/ModelChecker), pinned to a
commit in `Cargo.toml`.

Adapted from [BioModels Viewer](https://github.com/sys-bio/BioModelsViewer).
