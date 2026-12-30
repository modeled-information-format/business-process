---
id: "2caba0d6-1c23-894a-8465-dee137dae576"
type: "episodic"
created: "TIME"
modified: "TIME"
title: "Is \"Approve the order\" always done?"
summary: "3 sources of the process Handle an order do not agree."
namespace: "_episodic/disagreements"
entity:
  name: "Is \"Approve the order\" always done?"
  entity_type: "source-disagreement"
  entity_id: "DIS-2caba0d6"
  claims:
    -
      claim: "\"Approve the order\" is an activity: \"P on B\""
      evidence_id: "EP-B"
    -
      claim: "Handle an order (Q) does not have \"Approve the order\""
      evidence_id: "EQ"
    -
      claim: "In 2 of 8 cases that went on, the log has no \"Approve the order\""
      evidence_id: "RUN"
  disagreement_kind: "missing-element"
  suspected_cause: "unknown"
  resolution_state: "open"
relationships:
  -
    type: "disputes"
    target: "urn:mif:P-B"
  -
    type: "evidenced-by"
    target: "urn:mif:EP-B"
  -
    type: "evidenced-by"
    target: "urn:mif:EQ"
  -
    type: "evidenced-by"
    target: "urn:mif:RUN"
temporal:
  validFrom: "TIME"
  recordedAt: "TIME"
provenance:
  sourceType: "system_generated"
  sourceRef: "urn:mif:P"
  agent: "AGENT"
---

# Is "Approve the order" always done?

3 sources of the process Handle an order do not agree.

- "Approve the order" is an activity: "P on B" (EP-B)
- Handle an order (Q) does not have "Approve the order" (EQ)
- In 2 of 8 cases that went on, the log has no "Approve the order" (RUN)

## Relationships

- disputes [Approve the order](urn:mif:P-B)
- evidenced-by [EP-B](urn:mif:EP-B)
- evidenced-by [EQ](urn:mif:EQ)
- evidenced-by [Nine orders](urn:mif:RUN)
