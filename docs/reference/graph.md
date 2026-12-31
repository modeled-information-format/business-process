---
id: 40a30015-a2ef-4c1e-98e8-6b2d56e48fa8
type: semantic
created: '2026-12-30T14:45:24Z'
title: "What graph and context write"
---

# What `graph` and `context` write

`business-process graph` writes the records of a folder as one RDF graph, by way of their JSON-LD. Any program for RDF can read it. The records stay the source: change them, and make the graph again.

```text
business-process graph <FOLDER> [--ontologies <FOLDER>] [--mappings <FILE>] [--out <FILE>]
business-process context [--ontologies <FOLDER>] [--ontology <ID>]
```

| Option | Meaning |
|---|---|
| `--ontologies` | The folder with the ontologies. Without it, `.mif/ontologies` |
| `--mappings` | A Turtle file whose statements are added. `ontologies/business-process.mappings.ttl` relates our terms to those of other vocabularies |
| `--out` | A new file for the graph. Without it, the graph goes to the standard output |
| `--ontology` | The ontology whose context is printed. Without it, `business-process` |

The records are checked first, as `business-process check` does. If there is a problem, there is no graph.

## The graph

The graph is in N-Triples, one statement on each line, in the order of the letters. The same records give the same bytes, whatever the order of the files and of the links in them.

| In a record | In the graph |
|---|---|
| An attribute of `entity` | `https://mif-spec.dev/ns/ontology/<ontology>/attribute/<name>`, with the ontology that it comes from, also where another one states it again. `name`, `entity_type` and `entity_id` have the address that MIF gives them |
| A text, a number, true or false | A literal |
| A list of these | An RDF list, in its order |
| An object, a list of objects, or a name for which the ontologies state several forms | One literal of the type `rdf:JSON`. Nothing in it is lost, but a query sees it only as a whole |
| A link | `https://mif-spec.dev/ns/ontology/<ontology>/relationship/<name>`, with the ontology that it comes from. The links of MIF itself keep the address that MIF gives them |
| A text where RDF needs an address, such as a `sourceRef` or the id of an entity | The address, with each sign that cannot be in one as a number: a space becomes `%20`. If it is not whole, it stands behind `https://records.invalid/`, where nothing is to be found |

Two kinds of statement stand beside the JSON-LD, so that a query can follow the process: `<record> <link> <record>` for each link, and `<record> rdf:type <https://mif-spec.dev/ns/entityType/<type>>`.

The last line on the error output counts the records, the links and the statements. If a record says something that has no place in RDF, a line `Not in the graph:` names the file and the field, and the status is 1. If the numbers of records and links differ from those in the folder, the command fails.

## The context

The JSON-LD context of MIF does not know the attributes and links of an ontology, so without more they would be lost. `business-process context` makes the missing part from the ontology. `ontologies/business-process.context.jsonld` is its output, for use with other programs together with `ontologies/mif.context.jsonld`, which is a copy of that of MIF. After a change to the ontology, make it again; a test says if it is out of date.

MIF is to make such contexts itself, for every ontology ([epic 425](https://github.com/modeled-information-format/MIF/issues/425)). Then the module `context` of the command and both files can go. The addresses are the same as those of the epic: all 371 attributes and 71 links of ontology 0.2.0 were compared on 2026-12-30. The eight attributes that 0.3.0 added for automations were not. Versions 0.4.0 and 0.5.0 add no attribute and no link.

## The exit status

| Status | Meaning |
|---|---|
| 0 | Done |
| 1 | The check found problems and there is no graph, or the graph lacks what the error output names |
| 2 | The command was called wrongly |
| 3 | The file for the graph is already there |
| 4 | A record, an ontology or the mappings could not be used |
| 5 | The result could not be written |
