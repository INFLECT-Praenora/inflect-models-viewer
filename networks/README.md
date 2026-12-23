# Networks

The Network tab of the viewer draws these files. There is one connection file
per paper in [`connections`](connections), named after the paper's DOI. Each
file lists the model's species and which species changes which: the sign, the
model term, and where in the paper that term is written. The files were
written by hand from each paper's equations; they are not derived from the
SBML.

`build_data` joins each file to the validated models whose card has the same
DOI. [`network_config.json`](network_config.json) is used only for its
`edge_filter`: for a paper that also has a model this database does not hold,
it keeps only the connections of the model that is in it.

## Where they come from

Copied unchanged from the INFLECT network demo by Michael Getz:
[`demo/network`](https://github.com/Michael-Getz/inflect-models-db/tree/vis-demo/demo/network)
in `Michael-Getz/inflect-models-db`, branch `vis-demo`, commit
`047bd885ea22651b798007bb71e9c62f4b244cf0` (2026-12-22). They are kept here so
that the viewer does not depend on a personal repository. That repository is
under the Apache License 2.0, a copy of which is in [`LICENSE`](LICENSE).

How the files are written, and what counts as a species or a connection, is
described in the demo's
[`extract-connections`](https://github.com/Michael-Getz/inflect-models-db/blob/vis-demo/.claude/skills/extract-connections/SKILL.md)
instructions. The `file` and `sources_read` paths inside the files are relative
to the INFLECT literature collection they were written from, not to this
repository.

## Changing them

Edit or add a file here, following those instructions, and commit it: the
website is rebuilt with it. A new file must have the DOI of a model in
inflect-models-db, or it is not shown.

These are copies. A correction made here does not reach the demo, and one made
there does not reach this folder: copy it over by hand. When the files move
into inflect-models-db, the viewer can read them from there instead, and this
folder can go.
