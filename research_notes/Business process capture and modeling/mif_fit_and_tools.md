# MIF fit and tools for business processes

Study date: 2026-12-29. Sources are the local `main` checkouts under
`/Volumes/zircote/Projects/modeled-information-format/repos/`; every path below is relative to that
folder. `SPEC` means `MIF/SPECIFICATION.md`.

**How to read the claims.** [T] = tested here with the installed tools and throwaway files. [R] = only
read in a file. Checkouts: MIF 6a4c58e, ontologies 1bf822b, mif-rs 35261c9 (0.20.0), mif-retrieval
ce65ffa (0.1.0), mif-docs-plugin d031654, mif-release 6003606, obsidian-plugin 50a12c8.

**Version warning.** The installed programs are not the checked-out sources: `mif-cli`, `mif-mcp` and
`mif-retrieval` report 0.21.0; `mif-release` reports 0.4.0, which is behind its own `main`. A [T] claim
holds for the installed program.

**Short answer**

- MIF can record processes today as linked, typed, dated, sourced documents. It has no process
  semantics: no sequence, gateway, event or run type exists in the corpus.
- `enterprise-architecture` has a `business-process` type with four attributes at most. A new ontology
  should extend it and add the inside of the process.
- Most validators do **not** check a document against its ontology. `mif-release check` checks entity
  attributes. No general tool checks relationship endpoints against the ontology; a script in
  `design-patterns-for-ai` does and can be adapted.
- Facts about an edge (condition, share of cases) are kept in `metadata`, but the retrieval tools do
  not return them. Anything an agent must act on belongs in an entity attribute or its own document.

## Document model: what does a MIF document need?

### Takeaway

Three front matter fields and a non-empty body make a valid document: `id` (a UUID), `type`, `created`.
Everything else is optional to the schema. "Levels" formally grade implementations, not documents, but
the tools offer a per-document level check, and Level 3 there is lighter than one skill page suggests.

### Cited Findings

**Levels**

- The specification says the levels "grade implementations, not documents" — SPEC:2347. Level lists:
  Level 1 SPEC:2350, Level 2 SPEC:2358, Level 3 SPEC:2366.
- What the per-document check actually requires (`mif-cli validate --level N`; the same in the Node
  `mif-validate`):

| Level | Extra fields required | Source |
|---|---|---|
| 1 | `id`, `type`, `created`, non-empty body (from the schema itself) | MIF/schema/mif.schema.json:7-11, 53-57; mif-docs-plugin/schema/profiles/level-1.json |
| 2 | `namespace`, `modified`, `temporal` | mif-rs/crates/mif-schema/src/lib.rs:337-345; level-2.json |
| 3 | Level 2 plus `provenance` and `temporal.validFrom` | mif-rs/crates/mif-schema/src/lib.rs:346-358; level-3.json |

- **Conflict.** The `mif-frontmatter` skill lists `citations[]` and `relationships[]` as Level 3 fields
  (mif-docs-plugin/skills/mif-frontmatter/SKILL.md, "Level floors"). The checkers do not require them.
- [T] `mif-cli validate --level 2` failed a document without `namespace`, `modified` and `temporal`
  ("level-floor-violation"); a document with provenance and `validFrom` but no citations passed
  `--level 3`.
- A proposed record would give every field a level: MIF/docs/adr/ADR-025 (status: proposed).

**Fields.** Quick reference: SPEC:2746 (Appendix A). Schema: MIF/schema/mif.schema.json.

| Purpose | Field and rule | Source |
|---|---|---|
| Identity | `id`: a UUID; becomes `@id: urn:mif:<uuid>`. Never changes | mif.schema.json:29-33 |
| Concept type | `type`: `semantic`, `episodic` or `procedural`; nothing else | mif.schema.json:34-38; SPEC:329 |
| Names | `title`, `summary` (500 characters at most), `aliases[]`, `tags[]` | mif.schema.json:58, 85-94, 127-131 |
| Time stamps | `created`, `modified`: date-time with a zone | mif.schema.json:62-71; SPEC:2393 |
| Namespace | `a/b/c`; letters, digits, `_`, `-`. `_semantic`, `_episodic`, `_procedural` SHOULD match `type` | mif.schema.json:80-84; SPEC:1791 |
| Ontology | `ontology.id` required; `version` a semantic version or `latest`; `uri` optional. No other keys | mif.schema.json:587-612; SPEC:384, 412 |
| The thing described | `entity.name` required; `entity_type` (lowercase, hyphens), `entity_id` optional; **any other key allowed**, nested values included | mif.schema.json:613-633; SPEC:1349 |
| Things mentioned | `entities[]`: `"@type": EntityReference`, `entity: {"@id": "urn:mif:entity:<type>:<slug>"}`, optional `entityType`, `name`, `role` | MIF/schema/definitions/entity-reference.schema.json; SPEC:1308 |
| Relationships | `type` (kebab-case, optional `prefix:`), `target` (bundle path or `urn:mif:<uuid>`), optional `strength` 0-1, open `metadata`. **Closed: no other keys** | mif.schema.json:355-381; SPEC:1575, 1631 |
| Body mirror | One line per relationship under `## Relationships`: `- type [Text](target)` | SPEC:655 |
| Simple facts | `properties`: string, number, boolean or null only | mif.schema.json:132-138; SPEC:509 |
| Source files | `documents[]`: `"@type": DocumentReference`, `url` or `id`; optional `documentType` (`transcript`, `spreadsheet`, `dataset`, `video`, `email` and more), `hash`, `version`, `retrievedAt`, `title` | mif.schema.json:151-247; SPEC:523 |
| Citations | `"@type": Citation`, `citationType`, `citationRole`, `title`, `url` all required; optional `author`, `date`, `accessed`, `relevance`, `note`. Closed | mif.schema.json:248-351; SPEC:748 |
| Validity | `temporal.validFrom`, `validUntil`, `recordedAt`, `ttl`, `decay`. Closed | mif.schema.json:382-469; SPEC:1651 |
| Provenance | `sourceType` (5 values), `sourceRef`, `agent`, `agentVersion`, `confidence` 0-1, `trustLevel` (6 values); W3C PROV: `wasGeneratedBy`, `wasAttributedTo`, `wasDerivedFrom`, `wasRevisionOf`, `invalidatedAtTime`. Open | mif.schema.json:470-543; SPEC:2255-2340 |

- `confidence` belongs under `provenance`; the schema defines no confidence for one entity attribute or
  one citation (a citation has `relevance`).
- Which "where it came from" field to use: `documents` for a file the record was made from, `citations`
  for a published source, `provenance.sourceRef` for the event such as an interview,
  `provenance.wasDerivedFrom` for a PROV statement — SPEC:523-560.
- Time inside the subject (a step duration, a schedule) goes in `entity`, never in `temporal` —
  SPEC:3003.
- Files: a bundle is a folder of `.md` files, with `semantic/`, `episodic/`, `procedural/` recommended —
  SPEC:234. Paths SHOULD NOT hold spaces or brackets — SPEC §5.3 (from line 655).

**Minimal example**, copied from MIF/profiles/ai-memory/examples/level-1-minimal.md:

```markdown
---
id: 550e8400-e29b-41d4-a716-446655440000
type: semantic
created: '2026-01-15T10:30:00Z'
namespace: _semantic/preferences
---

User prefers dark mode for all applications.
```

**Full example.** The repository's own is MIF/profiles/ai-memory/examples/level-3-full.md (1-127), and
level-3-citations.md for citations. The nearest existing process record found is
MIF/docs/examples/memories/publishing/editorial-workflow-example.md: a real workflow whose steps, review
types and gates are **only prose and tables**. None of it is typed.

The process example below was written for these notes. [T] It passed `mif-cli validate --level 3`,
`okf_validate.py` and `mif-release check` with the ontology sketch in the next section.

```markdown
---
id: 6f1f3c52-0d5e-4f0e-9a53-3d1a3f6f5b01
type: procedural
created: 2026-12-29T09:00:00Z
modified: 2026-12-29T09:00:00Z
ontology:
  "@type": OntologyReference
  id: business-process
  version: 0.1.0
namespace: _procedural/processes
title: Match invoice to purchase order
summary: The accounts clerk matches each supplier invoice to its purchase order.
tags: [accounts-payable, as-is]
entity:
  name: Match invoice to purchase order
  entity_type: process-activity
  entity_id: AP-030
  process_id: AP
  activity_type: user
  display_order: 3
  status: observed
entities:
  - "@type": EntityReference
    entity: {"@id": "urn:mif:entity:technology:finance-system"}
    entityType: Technology
    name: Finance system
    role: uses
relationships:
  - type: activity-of
    target: urn:mif:6f1f3c52-0d5e-4f0e-9a53-3d1a3f6f5b02
  - type: followed-by
    target: urn:mif:6f1f3c52-0d5e-4f0e-9a53-3d1a3f6f5b03
    strength: 0.92
    metadata:
      condition: "amounts agree"
      observed_share: 0.92
documents:
  - "@type": DocumentReference
    id: urn:example:interview-2026-12-10
    documentType: transcript
    title: Interview with the accounts clerk
citations:
  - "@type": Citation
    citationType: documentation
    citationRole: supports
    title: Accounts payable procedure
    url: https://example.org/ap-procedure
    accessed: 2026-12-20
    note: "Section 4.2"
temporal:
  validFrom: 2026-12-10T00:00:00Z
  validUntil: null
  recordedAt: 2026-12-29T09:00:00Z
  ttl: P180D
provenance:
  sourceType: user_explicit
  sourceRef: interview:2026-12-10-ap-clerk
  agent: capture-agent
  confidence: 0.85
  trustLevel: user_stated
  wasDerivedFrom:
    - "@id": urn:example:interview-2026-12-10
  wasGeneratedBy:
    "@id": urn:example:activity:ap-capture
    "@type": prov:Activity
---

# Match invoice to purchase order

The accounts clerk opens the invoice and compares its amounts with the purchase order.

## Relationships

- activity-of [Accounts payable](urn:mif:6f1f3c52-0d5e-4f0e-9a53-3d1a3f6f5b02)
- followed-by [Approve payment](urn:mif:6f1f3c52-0d5e-4f0e-9a53-3d1a3f6f5b03)

## Citations

- [Accounts payable procedure](https://example.org/ap-procedure)
  - **Type**: documentation
  - **Role**: supports
```

### Inferences

- Use `procedural` for processes, activities and decisions-as-procedure; `semantic` for roles, rules,
  systems, metrics and information; `episodic` for interviews, runs, observed exceptions and changes.
- Set `entity_id` on every record: `mif-release` requires it and it must be unique in a release
  (mif-release/docs/reference/source-contract.md, "Record").

### Gaps

- The meaning of `confidence` per statement is not defined. A record with mixed certainty must be split.

## Ontology model: what must a new ontology follow?

### Takeaway

An ontology is one YAML file with `ontology.id` and `ontology.version`; everything else is optional.
Entity types and relationships are inherited through `extends`. The schema is loose: unknown keys,
missing traits and unknown endpoints all pass, so authors must check those themselves.

### Cited Findings

**Schema** (MIF/schema/ontology/ontology.schema.json)

| Block | Required | Allowed | Lines |
|---|---|---|---|
| `ontology` | `id` (`^[a-z][a-z0-9-]*$`), `version` (`N.N.N...`) | `description`, `schema_url`, `extends[]` | 8-41 |
| `namespaces` | none | tree of `description`, `type_hint`, `replaces`, `children` | 42-48, 111-136 |
| `entity_types[]` | `name` (lowercase, hyphens), `base` (one of three) | `description`, `traits[]`, `subtype_of[]`, `aliases[]`, `exemplars[]`, `negative_examples[]`, `schema` | 137-218 |
| `schema` in a type | none | `required[]`, `properties{}` | 199-216 |
| property | none | `type` (one JSON type), `description`, `format`, `pattern`, `items`, `enum` | 353-389 |
| `traits` | none | `description`, `extends[]`, `fields{}`, `requires[]` | 219-248 |
| `relationships` | none | `description`, `from[]`, `to[]`, `symmetric` | 249-276 |
| `discovery` | none | `enabled`, `confidence_threshold`, `patterns[]` or `content_patterns[]` and `file_patterns[]` | 70-108, 277-352 |

- No object in the schema sets `additionalProperties: false`, so keywords such as `minimum`, `minItems`,
  `uniqueItems` and nested `required` are accepted. `enterprise-architecture` uses them, for example
  ontologies/ontologies/enterprise-architecture.ontology.yaml:78-82 and 276-281.
- [T] Consequence: an unknown key (`x_exact_match` on a type, `inverse` on a relationship) passes
  validation and is **dropped without a warning** from the generated `.jsonld`
  (MIF/scripts/yaml2jsonld.py:81-156 copies only known keys).

**Inheritance and collisions**

- `extends` inherits entity types, traits and relationships across the whole chain. Parents are read
  first in listed order, each ontology once, the extending one last — SPEC:2119 (§10.8.7);
  MIF/docs/adr/ADR-029 (status: accepted, 2026-12).
- An entity type of the same name **replaces** the inherited one whole; fields are not merged —
  SPEC §10.8.7.
- The specification does not say how two definitions of one relationship combine (SPEC:2149-2150), nor
  whether namespaces and discovery patterns are inherited (SPEC:2160). In mif-rs the last definition
  replaces the earlier one — mif-rs/crates/mif-ontology/src/resolved.rs, `resolve`.
- **Conflict in the documentation.** Four places in the ontologies repository still say entity types are
  *not* inherited: ontologies/ontologies/README.md:130, docs/explanation/ontology-model.md:190,
  docs/how-to/add-a-domain-ontology.md:103, docs/tutorials/author-your-first-ontology.md:105 and 180
  (the root README.md:72 says so too). The accepted specification text wins.
- Same README (rule 2) says a child can *extend* an inherited relationship's `from`/`to`. mif-rs does not
  merge them. To add endpoints, redeclare the full lists or, better, use a new name.
- `mif-base` tells extending ontologies not to redeclare its four relationship names: narrow with
  `subtype_of` or choose a distinct name — ontologies/ontologies/mif-base.ontology.yaml:109-115.
- Traits: a shared ancestor is no conflict; two different definitions of one field are an error unless
  the entity type defines the field itself; the entity's own definition wins — SPEC:2032-2110.
  `validate-ontologies.py` does not check this — SPEC:2070. The Obsidian plugin does (`trait-conflict`).
- `subtype_of`: parents must exist in the chain, the child's `required` must include every parent
  `required` field, no cycles; a subtype may stand wherever its parent may — SPEC:1246-1273. Attributes
  are not copied from the parent, so repeat them (`EntityType::check_entity` uses only the type's own
  schema, mif-rs/crates/mif-ontology/src/entity_type.rs:160-177).

**Names and versions**

- Ontology ids and entity types: lowercase with hyphens. Attribute names in the corpus: snake_case.
- Relationship names must be kebab-case with no prefix. A name with an underscore cannot be used in a
  document — SPEC:1492. [T] `type: resolved_by` failed `mif-cli validate`. The how-to guide's own example
  still uses `resolved_by`, and `regulatory-legal` has `governed_by`, `applies_in` and others, so those
  cannot be used as written.
- Do not name an attribute `id` or `type` — SPEC:1381. Do not name a relationship after a term of the
  MIF context — SPEC:1486-1499. An attribute with a context term's name takes that term's meaning in RDF.
  Terms a process author is likely to hit: `role`, `name`, `description`, `version`, `date`, `note`,
  `summary`, `title`, `author`, `agent`, `confidence`, `strength`, `model`, `documents`, `aliases`,
  `content` (MIF/schema/context.jsonld).
- An attribute that is not a context term (such as `activity_type`) is in the JSON-LD document but is
  **left out of RDF** — SPEC:1349-1383.
- Any change to an ontology raises its `version`; add a line to CHANGELOG.md under `[Unreleased]` and
  regenerate the index — ontologies/CONTRIBUTING.md.
- Base namespaces take `_` (`_procedural/...`) — ontologies/docs/adr/ADR-001. In practice the corpus is
  mixed: `enterprise-architecture`, `engineering-base` and others declare the unprefixed tree
  (`semantic:`), `observability` and `platform-engineering` the prefixed one. The Obsidian plugin accepts
  both spellings (obsidian-plugin/src/engine/semantics.ts, `coveringNamespace`).

**Commands** [T] unless marked. Run from the `ontologies` root with PyYAML, Node and the npm packages.

```bash
# 1. Schema and subtype_of. CI fetches the schema; the local MIF copy works too.
ONTOLOGY_SCHEMA_PATH=<MIF>/schema/ontology/ontology.schema.json python3 scripts/validate-ontologies.py
# 2. Namespace trees.
python3 scripts/validate-namespaces.py
# 3. The JSON-LD projection, written beside the YAML. The script lives in the MIF repository.
python3 <MIF>/scripts/yaml2jsonld.py ontologies/<name>.ontology.yaml
# 4. The index: version, file, sha256, extends. Needs yq and jq.
bash scripts/gen-ontology-index.sh
bash scripts/gen-ontology-index.sh --check
# 5. The extends chain.
mif-cli ontology resolve <id> --ontologies-dir ontologies
```

- `npm run check:corpus` and `npm run build` check and build the published site [R] —
  ontologies/package.json.
- A corpus submission is two flat files, `ontologies/<name>.ontology.yaml` and `.ontology.jsonld`; no
  folder or README of its own — ontologies/docs/how-to/submit-an-ontology.md. For private use, put the
  YAML in the bundle's `.mif/ontologies/` — SPEC:2021.
- [T] What `validate-ontologies.py` catches: schema errors, and a subtype whose `required` lacks the
  parent's field. What it **misses**: a trait that does not exist, and a relationship endpoint that names
  no entity type. Both passed as "validated successfully".

**External vocabulary**

- There is no field for `exactMatch`, `closeMatch` or an external IRI: a search of the schemas, scripts,
  ontologies and documentation found none.
- What exists: `aliases` maps to `skos:altLabel`, `exemplars` to `skos:example`, `negative_examples` to a
  MIF term — MIF/schema/ontology/ontology.context.jsonld:73-84. `from`/`to` map to `rdfs:domain`/`range`
  (98-105), `symmetric` to `owl:SymmetricProperty` (106).
- `mif-release`'s `vocab` output writes *records* (not types) that form a hierarchy as SKOS —
  mif-release/docs/reference/outputs/vocab.md.

**A sketch that validates.** [T] Passed steps 1 and 2 beside the real corpus. It is a pattern to follow,
not a finished design:

```yaml
ontology:
  id: business-process
  version: "0.1.0"
  description: "Business process capture: activities, flow, decisions, events, and evidence"
  schema_url: https://mif-spec.dev/schema/ontology/ontology.schema.json
  extends: [mif-base, shared-traits, engineering-base, regulatory-legal, enterprise-architecture]
namespaces:
  procedural:
    children:
      processes: {description: "Processes and activities", type_hint: procedural}
entity_types:
  - name: process-activity
    description: "One unit of work inside a business process"
    base: procedural
    aliases: [task, process step]
    exemplars: ["The clerk matches the invoice to the purchase order"]
    traits: [owned, lifecycle]
    schema:
      required: [name, process_id, activity_type]
      properties:
        name: {type: string}
        process_id: {type: string, description: "entity_id of the business-process"}
        activity_type: {type: string, enum: [manual, user, service, rule, subprocess]}
        display_order: {type: integer, minimum: 1}
        status: {type: string, enum: [observed, confirmed, retired]}
relationships:
  activity-of:
    description: "The activity belongs to the process"
    from: [process-activity]
    to: [business-process]
  followed-by:
    description: "Control flow: the source finishes before the target starts"
    from: [process-activity]
    to: [process-activity]
  activity-performed-by:
    description: "The activity is performed by a role or organization unit"
    from: [process-activity]
    to: [role, organization-unit]
```

### Inferences

- Extending `enterprise-architecture` alone is enough for the chain; it already brings in `mif-base`,
  `shared-traits`, `engineering-base` and `regulatory-legal` (enterprise-architecture.ontology.yaml:27-31).
- Do not redeclare `performed-by`. The new definition would replace the inherited one for the chain and
  take away `business-capability` and `business-process` as sources. Use a new name such as
  `activity-performed-by`.
- Way round for external mappings: put the IRI in the type's `description`, and keep a separate SKOS
  mapping file in the repository. An `x_` key would pass but vanish from the `.jsonld`.

### Gaps

- No released rule tells how to name an inverse in an ontology. ADR-023 (`inverse`, `weight`), ADR-024
  (discovery strategies) and ADR-027 (edge validity) are all **proposed**, not accepted.

## Existing coverage: what do the ontologies hold today?

### Takeaway

The corpus covers the surroundings of a process (capability, role, unit, component, policy, control,
constraint, goal) but not its inside. `business-process` in `enterprise-architecture` is a stub, on
purpose.

### Cited Findings

**How `enterprise-architecture` 0.4.1 treats a process** (all lines in
ontologies/ontologies/enterprise-architecture.ontology.yaml)

- Definition: "A sequence of activities that produces a result; mapped to the capabilities it exercises,
  never part of the capability model" — 552-553. Base `procedural`, trait `owned` — 554-556.
- Its namespace is described as "never part of the model" — 55-57.
- Relationships that may start at it: `performed-by` to `organization-unit` (678-685),
  `uses-information` to `information-concept` (705-712), `exercises` to `business-capability` (720-726).
  None ends at it.

| Type (line) | Base, traits | Attributes (* required) |
|---|---|---|
| `business-process` (552) | procedural; owned | `name`* string, `trigger` string, `result` string |
| `role` (513) | semantic; none | `name`* string, `responsibilities` string[] |
| `organization-unit` (527) | semantic; owned | `name`* string, `parent_unit` string, `aliases` string[], `streams` string[] |
| `resource` (491) | semantic; owned | `name`* string, `resource_type` human, information, financial, physical, intellectual, relationship |
| `information-concept` (568) | semantic; owned | `name`* string, `definition`, `classification`, `regime` strings |
| `data-object` (588) | semantic; none | `name`* string, `system` string |

`owned` adds `owner {name, role, contact, department}` and `steward {name, role}`
(shared-traits.ontology.yaml:205-226).

**What it leaves out**

| Missing | Nearest thing today |
|---|---|
| Activities, tasks, subprocesses | none. The definition mentions activities but no type exists |
| Sequence | `value-stage.sequence` (236-257) orders stages of a value stream only |
| Gateways and conditions | none |
| Decisions in the flow | none; `architectural-decision` is about design |
| Events | `trigger`, one free-text string |
| Exceptions and rework | none; `constraint.exception_path` is about departing from a constraint |
| Variants; as-is and to-be | none; no status either, because `business-process` lacks the `lifecycle` trait |
| Runs, cases, measured times | none |
| Evidence | none in the ontology; use MIF `citations`, `documents`, `provenance` |
| Automation | none |
| Process to role, system, control or metric | none: `performed-by` ends only at `organization-unit`; `realized-by-component` starts only at a capability (648-654); `owned-by` does not list `business-process` (686-696); `constrains` cannot end at a process (602-611) |

**Other types worth reusing in `enterprise-architecture`**: `business-capability` (63), `value-stream`
(214), `value-stage` (236), `constraint` (259; EARS `statements`, `hardness`, `authority`,
`exception_path`, `acceptance_criteria`), `standard` (414), `stakeholder` (436), `goal` (451: `kind`,
`measure`, `target_date`), `course-of-action` (475). Relationships: `nested-in`/`has-part` (622-639,
capabilities and stages only), `supports` (640), `imposed-by` (655), `implemented-by` (669),
`confirmed-by` (697), `represents` (713), `requires-resource` (727), `contributes-to` (734), `changes`
(743), `delivers-value-to` (751), `refines` (773), `flows-to`/`flows-from` (787-800, **capabilities
only**).

**`engineering-base` 0.3.0** (ontologies/ontologies/engineering-base.ontology.yaml)

| Type (line) | Attributes (* required) |
|---|---|
| `component` (41) | `name`*, `responsibility`*, `dependencies[]`, `interfaces[]`, `owner` (string) |
| `architectural-decision` (74) | `decision`*, `rationale`*, `alternatives[]`, `consequences{}`, `status` |
| `delivery-metric` (135) | `metric_name`*, `definition`, `benchmark`, `source` |
| `engineering-practice` (161) | `practice_name`*, `description`, `evidence`, `origin` |
| `process-discipline` (186) | `discipline_name`*, `purpose`, `criteria`, `stage`. A governance discipline, not a business process |
| `control` (213) | `control_name`*, `control_type`, `framework_ref`, `statement` |
| `artifact` (240) | `name`*, `artifact_type`, `digest`, `uri` |
| `policy` (269) | `policy_name`*, `scope`, `enforcement` |
| `provenance` (292) | `subject`*, `builder`, `predicate_type`, `materials[]` |

Relationships: `depends-on-component` (360), `implements` (368, component to pattern or decision),
`governs` (379, control or policy to component or artifact, **not to a process**), `attests` (388).

**`regulatory-legal` 0.3.0** (ontologies/ontologies/regulatory-legal.ontology.yaml): `legal-act` (60),
`obligation` (152), `authority` (265), `legal-role` (323), `contract` (356), `control-mapping` (433:
`obligation_ref`*, `control_ref`*, `mapping_relation`*), `legal-procedure` (533; has `procedural_steps[]`),
`assessment` (569), `compliance-report` (604), `compliance-regulation` (636). Usable relationships:
`amends`, `cites`, `confers`, `imposes` (714), `regulates`, `satisfies` (728), `transposes`; those with
underscores cannot be used.

**Traits.** `mif-base` 2.1.0: `timestamped`, `confidence`, `provenance`
(mif-base.ontology.yaml:79-107). `shared-traits` 1.0.1 (file lines):

| Trait (line) | Use for processes |
|---|---|
| `lifecycle` (28) | `status` and `status_history[]` |
| `auditable` (72), `regulated` (127), `reviewed` (450), `quality_controlled` (483) | controls, sign-off, checks |
| `owned` (205), `stakeholders` (566) | owner, steward, parties |
| `scheduled` (294) | `schedule` with an RRULE recurrence |
| `measured` (333), `scored` (354) | `measurements[]` with metric, value, unit, time, method |
| `categorized` (376), `versioned` (533), `documented` (543), `cited` (520) | classification, version, links |
| `timeline` (551) | `timeline[]` of time, event, actor; for a run |

**Others**

- `mif-base`: no entity types; relationships `relates-to`, `supersedes`, `derived-from`,
  `conflicts-with` (116-138), open endpoints. Namespace `_procedural/runbooks` covers "Operational
  procedures, SOPs, playbooks" (62-64).
- `mif-generic` 1.1.0: `concept`, `person`, `organization`, `technology`, `file` (14-68), only `name`.
- `mif-docs` 1.1.0: 17 document types with no attributes (49-65), including `runbook`, `playbook`,
  `how-to-guide`, `decision-record`; relationships `realized-by` (70), `depends-on` (75).
- `software-engineering` 0.8.0: `incident-report` (33, episodic), `runbook` (82; `procedure[]` and
  `trigger` required), `deployment-procedure` (134; `steps[]` required). Closest models of ordered steps,
  but the order is only an array inside one record. `runbook` is also in `mif-docs`: a name collision.
- `data-engineering` 0.5.0: `data-contract` (46), `data-product` (84), `data-governance-policy` (114),
  `data-quality-rule` (150), `pipeline-pattern` (220).
- `observability` 0.4.1: `telemetry-signal` (179) as a subtype of `delivery-metric`. A useful example of
  `subtype_of` across ontologies.
- `research` 0.1.2: `inquiry` (48, episodic), `research-procedure` (68), `observation` (86: `variable`*,
  `value`*, `unit`, `method_ref`), `research-finding` (187: `statement`*, `evidence`, `confidence`).
  Closest models of evidence.

**Free names.** No ontology in the corpus declares these entity types: `activity`, `process-activity`,
`process-step`, `event`, `business-event`, `decision`, `process-decision`, `gateway`, `business-rule`,
`process-run`, `process-variant`, `exception`, `metric`, `process-metric`, `evidence`, `system`,
`application`, `automation-candidate`. Relationship names taken: `follows` (regenerative-agriculture),
`triggers` (heliophysics, software-engineering), `performed-by` (enterprise-architecture), `produces`
(research, biology-research-lab, trend-analysis), `uses` (software-security), `measures`
(psycholinguistics). Free: `precedes`, `followed-by`, `consumes`, `controls`.

### Inferences

- Reuse, do not redefine: `business-process`, `role`, `organization-unit`, `business-capability`,
  `information-concept`, `data-object`, `component`, `policy`, `control`, `constraint`, `goal`.
- Add: activity, gateway or decision point, event, business rule, exception, variant, run (episodic),
  process metric, evidence item, automation candidate; and links from an activity to role, component,
  information, control, metric and evidence.
- To give a process more attributes (status, level, version, as-is or to-be), either declare a subtype of
  `business-process`, or write the extra keys in `entity`, which is open. Redefining the type under the
  same name replaces it for the chain and forks its meaning.
- **Namespace trap.** `enterprise-architecture` files processes under `semantic/business-architecture/`
  with `type_hint: procedural` (55-57), while the type's base is `procedural`. A document there written
  as `_semantic/...` with `type: procedural` breaks SPEC §10.2's SHOULD, and the Obsidian plugin warns
  (`namespace-type`). Use `_procedural/processes`.

### Gaps

- Systems have no type of their own; `component` requires `responsibility`, which fits software better
  than a purchased application or a manual tool.

## Tools: what works for process records, and what are the limits?

### Takeaway

Writing, format checks, search, graph walking and releases all work now. Ontology-aware checking is
split across tools, and no genre exists for a business process.

### Cited Findings

| Need | Tool and command | Limits |
|---|---|---|
| Write | mif-docs skills: `playbook` (roles, phases, decisions), `sre-runbook` (one alert), `diataxis-how-to`, `ears-acceptance-criteria` (rules), `adr`, `compliance-audit`, `c4-model-diagram`; `mif-frontmatter` for front matter. `doc-set-planner` plans linked sets with four recipes | 47 skills; none for a business process, SOP or BPMN (searched the skills). `mif-docs-plugin/README.md`, `skills/` |
| Validate one file | `mif-cli validate FILE --level 1\|2\|3 [--resolve]`; MCP `validate_mif_document`; `npm run mif-validate -- FILE --level N` | Format only, never the ontology |
| Validate a bundle | `python MIF/scripts/okf_validate.py <bundle>` | Checks the body mirror, round trip, dates, broken links (a warning), and declared types with a prefix. MCP `validate_mif_corpus` does many files |
| Link completeness | MCP `check_document_set` | Finds targets that are not in the set; not whether types fit |
| Convert | `mif-cli emit-jsonld`, `emit-markdown`, `roundtrip`; `mif_convert.py emit-jsonld` | The Python one adds prefix IRIs from `.mif/config.yaml` |
| Simple search | `mif-cli ingest DIR`, `search --entity-type T`, `find-similar`, `get-passage`, `prune` | A vector store; no graph |
| Graph and search | `mif-retrieval index ROOT`, then `search`, `connect A --to B`, `impact`, `changes --since`, `gaps`, `entities merges`, `serve ROOT --stdio` | Reads ontologies only from `.mif/ontologies`. In development (README, "Status") |
| Release | `mif-release check`, `diff`, `build --version V --out DIR`, `verify`, `load` | Needs `release-profile.yaml`, a status attribute, and `entity_id` |
| View | Obsidian plugin: diagnostics, ontology health board, atlas, Lens, relationship graph, MIF table, MCP server | No process diagram; warnings, not a gate |

**mif-retrieval MCP tools** (mif-retrieval/docs/reference/mcp-server.md:129-212): 11 read-only tools.

- `find_path`: 1 to 6 hops, 4 by default. `expand_neighborhood`: 1 or 2 hops. `list_relationships`:
  depth 1 to 3, or `path` with one type and direction per hop, up to 4.
- `check_claims` checks **figures and dates only**; a sentence without one is not checked.
- `list_dependents` finds lines elsewhere that repeat changed text; `trace_impact` reports what others
  *say* of a document.
- [T] A document whose `precedes` relationship pointed at a second one gave `impact` = "0 lines in 0
  documents" for the second. The link itself was found by `connect` and `list_relationships`. So use
  those two, not `impact`, for structural dependency.
- [T] `changes` listed created documents by entity type. `gaps` reported a broken target.
- [T] A type the ontology does not define was indexed under that name with **no warning**. A wrong
  version gave the notice `ontology-version`; a missing definition gave `ontology-not-loaded`.
- Weights and inverses: declared in `.mif/config.yaml` under `relationship_types`; from an ontology only
  `symmetric` is read (mif-retrieval/crates/mif-retrieval-ingest/src/edge_types.rs:36-160).

**Relationship limits**

- [T] Extra keys must go in `metadata`. The index stores `metadata` (schema_v1.sql:30-34), but
  `list_relationships` returned the link's `strength` and not its `metadata`.
- [T] A type with a prefix, declared in `.mif/config.yaml` with `properties`, has its metadata checked:
  `okf_validate.py` rejected `bp:probability: 1.7` against `range: [0.0, 1.0]`. It also got its declared
  inverse (`bp:preceded-by`) in the index. The keys take the prefix (SPEC:1517).
- An ontology relationship (no prefix) cannot declare properties or an inverse, and `config.yaml` types
  cannot declare endpoints (SPEC:3038-3058). **One type cannot have all of these.**
- No ordering: `relationships[]` has no stated order meaning, and no tool reads one.
- An edge can carry `metadata.validFrom`/`validUntil`; mif-retrieval reads them
  (mif-retrieval/crates/mif-retrieval-core/src/reader.rs:307-308), but the rule is only proposed
  (ADR-027).
- A statement that needs its own sources, dates or links should be its own document — SPEC:2963.

**mif-release**

- Outputs: `graph` (JSON-LD), `tables` (CSV, JSON), `vocab` (SKOS), `archimate` (ArchiMate 3.1 exchange),
  `policy` (data for Open Policy Agent), `knowledge` (Amazon Bedrock documents), `schema`. Loaders: Open
  Policy Agent, static site, Bedrock, and, on `main` but not in 0.4.0, `retrieval-index`
  (mif-release/README.md, "Status").
- It is not tied to one ontology. A second fixture, mif-release/fixtures/vault-tool-lending/, shows a
  made-up ontology, and its `release-profile.yaml` is a good template.
- [T] With a two-type process profile, `check` passed and `build` wrote `graph`, `tables` and
  `archimate`, with `followed-by` mapped to ArchiMate `Triggering`.
- `tables/relationships.csv` holds only `type,from,to,binding`: `metadata` and `strength` are not there
  (mif-release/crates/mif-release-emit/src/outputs/tables.rs:16). `graph` keeps them.
- [T] The installed 0.4.0 does not resolve a relationship target given as a path; `urn:mif:<uuid>`
  works. `main` accepts paths (mif-release/CHANGELOG.md:34, `[Unreleased]`).

**Obsidian plugin** (obsidian-plugin/docs/reference/diagnostics.md:87-110): [R] checks that the ontology
loads, the namespace is declared, the entity type exists and has the right base, required fields are
present, and traits resolve and do not conflict. All are advisory warnings or notes. It checks that
required fields are **present**, not their values (src/engine/semantics.ts:166-168). Its health board
shows which types link to which "against what the ontology declares" (docs/reference/commands.md,
"Ontology views").

### Inferences

- A workable layout, following `design-patterns-for-ai`: the bundle root holds `.mif/config.yaml` and
  `.mif/ontologies/` with the new ontology and exact copies of its parents. Set
  `ontology.corpus: .mif/ontologies` in the release profile so one copy serves every tool (the option is
  documented in mif-release/docs/reference/profile.md:43). [T] `check` passed with this setting.
- For agents, serve the index with `mif-retrieval serve`. For systems, use the release's `graph` and
  `policy` outputs.

### Gaps

- The Obsidian plugin, the Bedrock and policy loaders, and `mif-release diff` were not run.
- No tool imports BPMN, DMN, XES or OCEL, and none exports them (none found in the command lists).

## Do validators check the entity and the relationship endpoints?

### Takeaway

Entity: only `mif-release check` (values), the Obsidian plugin (presence of required fields) and one
repository script do. Endpoints: only that script, `design-patterns-for-ai/_tools/ontology_check.py`.
Trait fields: none of the tested tools checks them.

### Cited Findings

Test bundle: activities with an enum violation, a wrong type, an unknown entity type, an unknown
relationship, a wrong ontology version, and an activity linked to a role where the ontology allows only
an activity.

| Defect | `mif-cli validate`, MCP `validate_mif_document` [T] | `mif-cli ingest` [T] | `okf_validate.py` [T] | `mif-retrieval index` [T] | `mif-release check` 0.4.0 [T] | Obsidian [R] |
|---|---|---|---|---|---|---|
| Enum value or type wrong in `entity` | passes | not run | passes | indexes, silent | **fails**, names the attribute | not checked |
| Required attribute missing | passes (`mif-cli` only) | not run | not run | not run | **fails**, names the attribute | warns |
| Unknown entity type | passes | **stores it** | passes | indexes, silent | skipped as "not a record" | warns |
| Trait field of the wrong type | passes | not run | passes | indexes, silent | **passes** | not checked |
| Relationship name not in the ontology | passes | stores it | passes | indexes, silent | ignored unless the profile lists it | health board |
| Endpoint type not allowed | passes | not run | passes | indexes, silent | checked against the **profile**, not the ontology | health board |
| Target does not exist | passes | not run | warns | lists as dangling | fails | warns |
| Wrong ontology version | passes | stores it | passes | notice | fails | note |

- [T] Proof that `mif-release` trusts the profile and not the ontology: with a profile rule
  `precedes: activity -> role`, `check` passed, although the ontology allowed only activity to activity.
- Why traits slip through: the schema applied is only the type's own `required` and `properties`, extra
  attributes allowed — mif-rs/crates/mif-ontology/src/entity_type.rs:125-177. mif-ontology does not load
  traits at all (lib.rs:99, 129).
- The specification says a tool MAY check a document against its ontology and that the reference
  validator does not — SPEC:409.
- `design-patterns-for-ai/_tools/ontology_check.py` [R] checks endpoints (function `check_relationships`,
  from line 116), entity attributes, entity files, namespaces and names over the `extends` chain. It says
  so itself (lines 5-25): the plugin "does not check relationships against the ontology". It compares
  types by name and does not follow `subtype_of`.
- `mif-docs-plugin/scripts/validate-ontology.mjs` checks only that plugin's own examples.

### Inferences

- A business-process repository needs its own check in continuous integration: run `okf_validate.py`, the
  per-file validator, `mif-release check`, and an adapted `ontology_check.py` with support for
  `subtype_of` and trait fields.
- To have a trait's value checked by `mif-release`, repeat the attribute in the entity type's `schema`,
  as `enterprise-architecture` does with `status`.

### Gaps

- `mif-release` `main` was not built, so its behaviour after 0.4.0 is known only from its documents.

## Gaps: what can MIF not express well, and what is the way round?

### Takeaway

The main gaps are conditional flow, order, runs in volume, and checks that need the whole graph. Each
has a way round using documents of their own, entity attributes, or a source file by reference.

### Cited Findings

The limits are sourced in the sections above; the ways round are proposals from this study.

| Gap | Why | Way round |
|---|---|---|
| Conditional flow | An edge has only type, target, strength and open metadata; retrieval does not return metadata | Make each gateway a document with an `outcomes[]` attribute (condition, share, target id) as well as plain edges |
| Order | No ordering in relationships | `followed-by` edges are the truth; `display_order` on the activity is only for reading. For a short procedure, one record with a `steps[]` array is enough |
| Loops and parallel paths | No join or split meaning | `gateway_kind`: exclusive, parallel, inclusive, event-based. Loops are ordinary edges |
| Who, with what, under which rule (three or more parties) | Edges join two documents | Make the assignment or rule its own document (SPEC:2963), or put attributes on the activity |
| Edge rules and edge properties together | Ontology types have endpoints, `config.yaml` types have properties and inverses | Use ontology types without a prefix; carry conditions in entities. Declare inverses in `config.yaml` for retrieval only |
| Inverse names | Not in the ontology schema; ADR-023 is proposed | Store one direction only (SPEC §8.1.1); use `direction: incoming` when asking |
| Runs and event logs in volume | One Markdown file for each record | Keep the log outside; point to it with `documents[]` (`documentType: dataset`, `hash`). Record summaries and notable cases as `episodic` documents |
| Durations, costs, frequencies | Not in the core | Attributes on a metric or observation, with unit, period, method and sample size |
| As-is, to-be and variants | `supersedes` says a record is replaced, which a variant is not | A `model_state` attribute, a `variant-of` relationship, and `temporal.validFrom` for the change date |
| Certainty for each statement | `confidence` is for the whole document | Split contested statements into evidence documents; link with `citations` or a relationship |
| Interview without an address | A citation requires `url` in URI form | Use `documents[]` with `id`, or `provenance.sourceRef`; or make the interview an `episodic` document and link to it |
| Person data | Nothing prevents names in records | Record roles, as `enterprise-architecture` does (line 514); use `mif-retrieval index --pii-check block` [R] |
| Mapping to BPMN, PROV, ArchiMate or other terms | No mapping field in the ontology schema | IRI in the description, a separate SKOS file, and the `archimate` output for models |
| Ontology attributes in RDF | Attributes that are not context terms are dropped (SPEC:1349) | Build the knowledge graph from the JSON-LD documents with a project context, or model key facts as relationships |
| Two ontologies, one relationship name | RDF gives both the same address (SPEC:1486) | Choose distinct names, such as `activity-performed-by` |
| Diagrams | No layout in MIF | Mermaid in the body, or the BPMN file by reference; the typed records stay the source |
| Graph rules (every activity reachable, every split joined, every process has an owner) | No tool checks them | A small script over `mif-cli emit-jsonld` output or the release `graph` |
| Automation controls (allowed actions, approvals, stop rules) | No type in the corpus | New entity attributes; the `policy` output can feed Open Policy Agent |

### Inferences

- Size of a record: one document per process, activity, decision point, rule, role, system and evidence
  item. Fields that never need their own source or link stay as attributes.
- ArchiMate direction: composition runs from the whole to the part. A relationship named `activity-of`
  runs from the part, so mapping it to `Composition` exports it backwards. Use a `has-activity`
  relationship if that output matters.

### Gaps

- Whether the maintainers would accept a business-process ontology into the corpus, or changes such as
  `inverse`, was not determined.
- How retrieval behaves with thousands of activity documents was not measured.

#### Test record

Files: a throwaway folder on the computer that ran the tests, not kept.
`vault/` holds the deliberate defects, `v2/` the endpoint tests, `v3/` the passing example, `v4/` the same with
ontologies in `.mif/ontologies`, `rel/` the built release, `corpus/` a copy of the ontologies. A private Python environment was made there; nothing
was installed globally, no repository was changed, and the shared vector stores were not used.
